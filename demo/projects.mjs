import { sample } from "./sample.mjs";

const settlement = {
  NIGHTLY:
    "       identification division.\n       program-id. NIGHTLY.\n       data division.\n       working-storage section.\n       01 sales-total pic 9(7)v99 value 12500.00.\n       01 refund-total pic 9(7)v99 value 500.00.\n       01 payout pic s9(7)v99 value zero.\n       procedure division.\n           CALL 'SETTLE' using sales-total refund-total payout\n           CALL 'AUDITLOG' using payout\n           stop run.\n",
  SETTLE:
    "       identification division.\n       program-id. SETTLE.\n       data division.\n       working-storage section.\n       01 proceeds pic s9(7)v99.\n       01 reversal pic s9(7)v99.\n       linkage section.\n       01 gross-sales pic 9(7)v99.\n       01 refunds pic 9(7)v99.\n       01 payout pic s9(7)v99.\n       procedure division using gross-sales refunds payout.\n           CALL 'CAPTURE' using gross-sales proceeds\n           CALL 'REFUND' using refunds reversal\n           compute payout = proceeds - reversal\n           CALL 'LEDGER' using payout\n           goback.\n",
  CAPTURE:
    "       identification division.\n       program-id. CAPTURE.\n       data division.\n       working-storage section.\n       01 service-fee pic 9(7)v99.\n       linkage section.\n       01 gross-amount pic 9(7)v99.\n       01 net-amount pic s9(7)v99.\n       procedure division using gross-amount net-amount.\n           CALL 'FEECALC' using gross-amount service-fee\n           compute net-amount = gross-amount - service-fee\n           goback.\n",
  REFUND:
    "       identification division.\n       program-id. REFUND.\n       data division.\n       working-storage section.\n       01 service-fee pic 9(7)v99.\n       linkage section.\n       01 gross-amount pic 9(7)v99.\n       01 net-amount pic s9(7)v99.\n       procedure division using gross-amount net-amount.\n           CALL 'FEECALC' using gross-amount service-fee\n           compute net-amount = gross-amount - service-fee\n           goback.\n",
  FEECALC:
    "       identification division.\n       program-id. FEECALC.\n       data division.\n       working-storage section.\n       01 fee-rate pic 9v9(4).\n       linkage section.\n       01 gross-amount pic 9(7)v99.\n       01 service-fee pic 9(7)v99.\n       procedure division using gross-amount service-fee.\n           CALL 'RATETBL' using fee-rate\n           compute service-fee rounded = gross-amount * fee-rate\n           goback.\n",
  RATETBL:
    "       identification division.\n       program-id. RATETBL.\n       data division.\n       linkage section.\n       01 fee-rate pic 9v9(4).\n       procedure division using fee-rate.\n           move 0.0225 to fee-rate\n           goback.\n",
  LEDGER:
    "       identification division.\n       program-id. LEDGER.\n       data division.\n       linkage section.\n       01 payout pic s9(7)v99.\n       procedure division using payout.\n           CALL 'GLPOST' using payout\n               on exception display 'GLPOST offline - preview only'\n           end-call\n           goback.\n",
  AUDITLOG:
    "       identification division.\n       program-id. AUDITLOG.\n       data division.\n       working-storage section.\n       01 formatted-total pic -z,zzz,zz9.99.\n       linkage section.\n       01 payout pic s9(7)v99.\n       procedure division using payout.\n           move payout to formatted-total\n           display 'Merchant M1042 net payout ' formatted-total\n           goback.\n",
};

function project(rows) {
  return Object.fromEntries(
    Object.entries(rows).map(([id, statements]) => [
      id,
      [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. " + id + ".",
        "PROCEDURE DIVISION.",
        ...statements.map(
          (item) => "    " + (item.startsWith("DISPLAY") ? item : "CALL '" + item + "'") + ".",
        ),
        "    GOBACK.",
      ]
        .map((line) => "       " + line)
        .join("\n"),
    ]),
  );
}

export const samples = {
  batch: {
    title: "Batch · Reconciliation",
    focus: "RECON",
    programs: {
      "JOB:ENDDAY": "//ENDDAY JOB CLASS=A\n//BALANCE EXEC PGM=RECON",
      RECON: [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. RECON.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "COPY TOTALS.",
        "01 WS-CHECK PIC X(8) VALUE 'VERIFY'.",
        "PROCEDURE DIVISION.",
        "    IF WS-TOTAL > 0",
        "        CALL WS-CHECK USING WS-TOTAL",
        "    END-IF.",
        "    GOBACK.",
      ].join("\n"),
      "COPY:TOTALS": "01 WS-TOTAL PIC 9(8) VALUE 100.\nCOPY LIMITS.",
      "COPY:LIMITS": "01 WS-LIMIT PIC 9(8) VALUE 500.",
      VERIFY: [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. VERIFY.",
        "DATA DIVISION.",
        "LINKAGE SECTION.",
        "01 AMOUNT-IN PIC 9(8).",
        "PROCEDURE DIVISION USING AMOUNT-IN.",
        "    IF AMOUNT-IN > 500",
        "        CALL 'RECON'",
        "    END-IF.",
        "    GOBACK.",
      ].join("\n"),
    },
  },
  payroll: { title: "Payroll", programs: sample, focus: "TAXCALC" },
  banking: { title: "Banking · Merchant settlement", programs: settlement, focus: "FEECALC" },
  insurance: {
    title: "Insurance · Claims",
    focus: "COVERAGE",
    programs: project({
      CLAIMRUN: ["VALIDATE", "ADJUST", "PAYCLAIM"],
      VALIDATE: ["POLICY", "COVERAGE"],
      ADJUST: ["COVERAGE", "DEDUCT"],
      POLICY: ["POLICYDB"],
      COVERAGE: ["POLICY", "LIMITS"],
      LIMITS: ["DISPLAY 'CHECK POLICY LIMITS'"],
      DEDUCT: ["DISPLAY 'APPLY DEDUCTIBLE'"],
      PAYCLAIM: ["BANKPOST"],
    }),
  },
  retail: {
    title: "Retail · Checkout",
    focus: "PRICING",
    programs: project({
      CHECKOUT: ["BASKET", "PROMOS", "RECEIPT"],
      BASKET: ["PRICING", "STOCK"],
      PROMOS: ["PRICING"],
      PRICING: ["CATALOG"],
      CATALOG: ["DISPLAY 'READ SKU PRICE'"],
      STOCK: ["WAREHOUSE"],
      RECEIPT: ["DISPLAY 'PRINT RECEIPT'"],
      REPRICE: ["PRICING"],
    }),
  },
};

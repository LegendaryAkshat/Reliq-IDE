import type { AnswerBlock } from "@/api/client";

export interface AgentArtifactPayload {
  capability?: string;
  summary?: string;
  purpose?: string;
  inputs?: string[];
  outputs?: string[];
  dependencies?: string[];
  business_processes?: string[];
  rules?: {
    rule_id?: string;
    description?: string;
    condition?: string;
    action?: string;
  }[];
  assumptions?: string[];
  confidence?: number;
  evidence?: string[];
  raw?: Record<string, unknown>;
}

export interface InvestigationMessage {
  role: "user" | "assistant";
  content: string;
  answerBlocks?: AnswerBlock[];
  answerHeader?: string;
  unverifiableClaims?: { claim: string; reason: string }[];
  evidenceCount?: number;
  /** Structured explain / business-rules agent outputs */
  agentArtifacts?: AgentArtifactPayload[];
}

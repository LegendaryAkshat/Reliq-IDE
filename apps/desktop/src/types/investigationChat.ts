import type { AnswerBlock } from "@/api/client";

export interface InvestigationMessage {
  role: "user" | "assistant";
  content: string;
  answerBlocks?: AnswerBlock[];
  answerHeader?: string;
}

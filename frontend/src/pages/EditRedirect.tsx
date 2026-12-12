// /story/:id/bearbeiten – loads the story and shows the matching form (S7).

import { LoadingBlock } from "../components/StoryCard";
import { useParams } from "react-router";
import { useT } from "../i18n";
import { api } from "../lib/api";
import { useLoad } from "../lib/hooks";
import { editTokens } from "../lib/storage";
import { PositiveFormPage } from "./PositiveForm";
import { NotEditable, ProblemFormPage } from "./ProblemForm";

export function EditRedirect() {
  const { t } = useT();
  const { id = "" } = useParams();
  const story = useLoad(() => api.get(id), [id]);
  if (!editTokens.get(id)) return <NotEditable id={id} />;
  if (story.loading) return <LoadingBlock label={t.form.loadingStory} height={220} />;
  if (!story.data) return <NotEditable id={id} />;
  return story.data.kind === "problem" ? <ProblemFormPage /> : <PositiveFormPage />;
}

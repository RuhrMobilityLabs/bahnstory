import { Suspense, lazy } from "react";
import { BrowserRouter, Route, Routes } from "react-router";
import { Layout } from "./components/Layout";
import { LoadingBlock } from "./components/StoryCard";
import { EditRedirect } from "./pages/EditRedirect";
import { Home } from "./pages/Home";
import { NewChoice } from "./pages/NewChoice";
import { PositiveFormPage } from "./pages/PositiveForm";
import { ProblemFormPage } from "./pages/ProblemForm";
import { Statistics } from "./pages/Statistics";
import { Stories } from "./pages/Stories";
import { StoryDetail } from "./pages/StoryDetail";
import { Takeover } from "./pages/Takeover";
import { Imprint, Info, NotFound, Privacy } from "./pages/TextPages";

// Moderation is only for operators: a separate chunk, not linked anywhere (V9).
const Admin = lazy(() => import("./pages/Admin"));

export function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route element={<Layout />}>
          <Route index element={<Home />} />
          <Route path="storys" element={<Stories />} />
          <Route path="statistik" element={<Statistics />} />
          <Route path="neu" element={<NewChoice />} />
          <Route path="neu/problem" element={<ProblemFormPage />} />
          <Route path="neu/lichtblick" element={<PositiveFormPage />} />
          <Route path="story/:id" element={<StoryDetail />} />
          <Route path="story/:id/bearbeiten" element={<EditRedirect />} />
          <Route path="story/:id/uebernehmen" element={<Takeover />} />
          <Route path="info" element={<Info />} />
          <Route path="datenschutz" element={<Privacy />} />
          <Route path="impressum" element={<Imprint />} />
          <Route
            path="admin"
            element={
              <Suspense fallback={<LoadingBlock label="…" height={160} />}>
                <Admin />
              </Suspense>
            }
          />
          <Route path="*" element={<NotFound />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}

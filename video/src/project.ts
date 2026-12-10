/** What this video is about: names, links, thumbnail words, the parts card, the YouTube text. */
import { Project } from "./kit/types";

export const PROJECT: Project = {
  slug: "TODO",
  name: "TODO Robot Name",
  titleLines: ["TODO", "Name"],
  kicker: "Full build guide",
  author: "Juan Manuel Young Hoyos",
  handle: "@Youngermaster",
  org: "Project Olivaw",
  repo: "github.com/Project-Olivaw/TODO",
  links: [{ what: "Models, manual, parts list", url: "github.com/Project-Olivaw/TODO" }],
  // A manual picture name (docs/manual/img/<name>.png) or a path under public/ ("assets/hero.png").
  // Empty until there is one.
  hero: "",
  map: "",
  // The thumbnail: at most three short lines and one badge. It must read at the size of a stamp.
  thumb: { lines: ["TODO", "WORDS"], badge: "TODO" },
  parts: {
    items: [],
    footer: "TODO the bought parts in one line · full list in the manual",
  },
  youtube: {
    titles: ["TODO title with the hook", "TODO plain title", "TODO searchable title"],
    about: "TODO two lines: what it is and why it is interesting.",
    partsLine: "Parts: TODO.",
    tags: "TODO, comma, separated",
  },
};

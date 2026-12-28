export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter((doc) => doc.id.startsWith("command/") && doc.id !== "command")
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Synopkg provides several commands to lint, fix, format, and update dependencies in your monorepo.

  {pages.map((page) => (
    
  ))}

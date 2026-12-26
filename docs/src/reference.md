export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter((doc) => doc.id.startsWith("reference/") && doc.id !== "reference")
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Reference documentation covering dependency types, specifier types, status codes, and glossary of terms used throughout Synopkg.

  {pages.map((page) => (
    
  ))}

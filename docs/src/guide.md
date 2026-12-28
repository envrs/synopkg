export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter((doc) => doc.id.startsWith("guide/") && doc.id !== "guide")
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Step-by-step guides to help you get the most out of Synopkg in your JavaScript monorepo.

  {pages.map((page) => (
    
  ))}

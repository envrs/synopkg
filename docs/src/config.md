export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter((doc) => doc.id.startsWith("config/") && doc.id !== "config")
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Configure synopkg's behavior using a `.synopkgrc` file in your project root. These options control formatting, sorting, dependency management, and version constraints.

  {pages.map((page) => (
    
  ))}

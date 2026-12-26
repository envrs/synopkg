// Populate the sidebar
//
// This is a script, and not included directly in the page, to control the total size of the book.
// The TOC contains an entry for each page, so if each page includes a copy of the TOC,
// the total size of the page becomes O(n**2).
class MDBookSidebarScrollbox extends HTMLElement {
    constructor() {
        super();
    }
    connectedCallback() {
        this.innerHTML = '<ol class="chapter"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="index.html"><strong aria-hidden="true">1.</strong> Introduction</a></span></li><li class="chapter-item expanded "><li class="part-title">Guide</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide.html"><strong aria-hidden="true">2.</strong> Guide Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide/getting-started.html"><strong aria-hidden="true">2.1.</strong> Getting Started</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide/migrate-v14.html"><strong aria-hidden="true">2.2.</strong> Migrate V14</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide/migrate-v15.html"><strong aria-hidden="true">2.3.</strong> Migrate V15</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide/peer-dependencies.html"><strong aria-hidden="true">2.4.</strong> Peer Dependencies</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="guide/whats-new.html"><strong aria-hidden="true">2.5.</strong> Whats New</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Commands</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command.html"><strong aria-hidden="true">3.</strong> Commands Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/fix.html"><strong aria-hidden="true">3.1.</strong> Fix</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/format.html"><strong aria-hidden="true">3.2.</strong> Format</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/json.html"><strong aria-hidden="true">3.3.</strong> Json</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/lint.html"><strong aria-hidden="true">3.4.</strong> Lint</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/list.html"><strong aria-hidden="true">3.5.</strong> List</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="command/update.html"><strong aria-hidden="true">3.6.</strong> Update</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Configuration</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config.html"><strong aria-hidden="true">4.</strong> Configuration Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/custom-types.html"><strong aria-hidden="true">4.1.</strong> Custom Types</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/dependency-groups.html"><strong aria-hidden="true">4.2.</strong> Dependency Groups</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/format-bugs.html"><strong aria-hidden="true">4.3.</strong> Format Bugs</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/format-repository.html"><strong aria-hidden="true">4.4.</strong> Format Repository</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/indent.html"><strong aria-hidden="true">4.5.</strong> Indent</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/max-concurrent-requests.html"><strong aria-hidden="true">4.6.</strong> Max Concurrent Requests</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/minimum-release-age-exclude.html"><strong aria-hidden="true">4.7.</strong> Minimum Release Age Exclude</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/minimum-release-age.html"><strong aria-hidden="true">4.8.</strong> Minimum Release Age</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/severity.html"><strong aria-hidden="true">4.9.</strong> Severity</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/sort-az.html"><strong aria-hidden="true">4.10.</strong> Sort Az</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/sort-exports.html"><strong aria-hidden="true">4.11.</strong> Sort Exports</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/sort-first.html"><strong aria-hidden="true">4.12.</strong> Sort First</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/sort-packages.html"><strong aria-hidden="true">4.13.</strong> Sort Packages</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/source-mode.html"><strong aria-hidden="true">4.14.</strong> Source Mode</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/source.html"><strong aria-hidden="true">4.15.</strong> Source</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/strict.html"><strong aria-hidden="true">4.16.</strong> Strict</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="config/synopkgrc.html"><strong aria-hidden="true">4.17.</strong> .synopkgrc</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Version Groups</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups.html"><strong aria-hidden="true">5.</strong> Version Groups Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/banned.html"><strong aria-hidden="true">5.1.</strong> Banned</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/catalog.html"><strong aria-hidden="true">5.2.</strong> Catalog</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/highest-semver.html"><strong aria-hidden="true">5.3.</strong> Highest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/ignored.html"><strong aria-hidden="true">5.4.</strong> Ignored</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/lowest-semver.html"><strong aria-hidden="true">5.5.</strong> Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/pinned.html"><strong aria-hidden="true">5.6.</strong> Pinned</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/range-only.html"><strong aria-hidden="true">5.7.</strong> Range Only</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/same-minor.html"><strong aria-hidden="true">5.8.</strong> Same Minor</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/same-range.html"><strong aria-hidden="true">5.9.</strong> Same Range</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="version-groups/snapped-to.html"><strong aria-hidden="true">5.10.</strong> Snapped To</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Semver Groups</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="semver-groups.html"><strong aria-hidden="true">6.</strong> Semver Groups Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="semver-groups/ignored.html"><strong aria-hidden="true">6.1.</strong> Ignored</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="semver-groups/with-range.html"><strong aria-hidden="true">6.2.</strong> With Range</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Update Groups</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="update-groups.html"><strong aria-hidden="true">7.</strong> Update Groups Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="update-groups/ignored.html"><strong aria-hidden="true">7.1.</strong> Ignored</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="update-groups/targeted.html"><strong aria-hidden="true">7.2.</strong> Targeted</a></span></li></ol><li class="chapter-item expanded "><li class="part-title">Value Groups</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="value-groups.html"><strong aria-hidden="true">8.</strong> Value Groups Overview</a></span></li><li class="chapter-item expanded "><li class="part-title">Status Codes</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/bugs-property-is-not-formatted.html"><strong aria-hidden="true">9.</strong> Bugs Property Is Not Formatted</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/cannot-infer-catalog-file.html"><strong aria-hidden="true">10.</strong> Cannot Infer Catalog File</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/depends-on-invalid-local-package.html"><strong aria-hidden="true">11.</strong> Depends On Invalid Local Package</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/depends-on-missing-catalog-definition.html"><strong aria-hidden="true">12.</strong> Depends On Missing Catalog Definition</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/depends-on-missing-snap-target.html"><strong aria-hidden="true">13.</strong> Depends On Missing Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-catalog-and-catalogs-disagree.html"><strong aria-hidden="true">14.</strong> Differs To Catalog And Catalogs Disagree</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-catalog.html"><strong aria-hidden="true">15.</strong> Differs To Catalog</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-highest-or-lowest-semver-minor.html"><strong aria-hidden="true">16.</strong> Differs To Highest Or Lowest Semver Minor</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-highest-or-lowest-semver.html"><strong aria-hidden="true">17.</strong> Differs To Highest Or Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-local.html"><strong aria-hidden="true">18.</strong> Differs To Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-npm-registry.html"><strong aria-hidden="true">19.</strong> Differs To Npm Registry</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-pin.html"><strong aria-hidden="true">20.</strong> Differs To Pin</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/differs-to-snap-target.html"><strong aria-hidden="true">21.</strong> Differs To Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/exports-property-is-not-sorted.html"><strong aria-hidden="true">22.</strong> Exports Property Is Not Sorted</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/invalid-local-version.html"><strong aria-hidden="true">23.</strong> Invalid Local Version</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-banned.html"><strong aria-hidden="true">24.</strong> Is Banned</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-catalog-definition.html"><strong aria-hidden="true">25.</strong> Is Catalog Definition</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-catalog.html"><strong aria-hidden="true">26.</strong> Is Catalog</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-highest-or-lowest-semver.html"><strong aria-hidden="true">27.</strong> Is Highest Or Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-identical-to-local.html"><strong aria-hidden="true">28.</strong> Is Identical To Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-identical-to-pin.html"><strong aria-hidden="true">29.</strong> Is Identical To Pin</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-identical-to-snap-target.html"><strong aria-hidden="true">30.</strong> Is Identical To Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-ignored.html"><strong aria-hidden="true">31.</strong> Is Ignored</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-local-and-valid.html"><strong aria-hidden="true">32.</strong> Is Local And Valid</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-non-semver-but-identical.html"><strong aria-hidden="true">33.</strong> Is Non Semver But Identical</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-override-reference.html"><strong aria-hidden="true">34.</strong> Is Override Reference</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-override-removal.html"><strong aria-hidden="true">35.</strong> Is Override Removal</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/is-scoped-override.html"><strong aria-hidden="true">36.</strong> Is Scoped Override</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/match-conflicts-with-highest-or-lowest-semver.html"><strong aria-hidden="true">37.</strong> Match Conflicts With Highest Or Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/match-conflicts-with-local.html"><strong aria-hidden="true">38.</strong> Match Conflicts With Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/match-conflicts-with-snap-target.html"><strong aria-hidden="true">39.</strong> Match Conflicts With Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/matches-semver-group.html"><strong aria-hidden="true">40.</strong> Matches Semver Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/mismatch-conflicts-with-highest-or-lowest-semver.html"><strong aria-hidden="true">41.</strong> Mismatch Conflicts With Highest Or Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/mismatch-conflicts-with-local.html"><strong aria-hidden="true">42.</strong> Mismatch Conflicts With Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/mismatch-conflicts-with-snap-target.html"><strong aria-hidden="true">43.</strong> Mismatch Conflicts With Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/missing-from-catalog-and-non-semver-mismatch.html"><strong aria-hidden="true">44.</strong> Missing From Catalog And Non Semver Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/missing-from-catalog.html"><strong aria-hidden="true">45.</strong> Missing From Catalog</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/non-semver-mismatch.html"><strong aria-hidden="true">46.</strong> Non Semver Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/not-using-catalog-and-catalog-unknown.html"><strong aria-hidden="true">47.</strong> Not Using Catalog And Catalog Unknown</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/not-using-catalog.html"><strong aria-hidden="true">48.</strong> Not Using Catalog</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/package-properties-are-not-sorted.html"><strong aria-hidden="true">49.</strong> Package Properties Are Not Sorted</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/pin-overrides-semver-range-mismatch.html"><strong aria-hidden="true">50.</strong> Pin Overrides Semver Range Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/pin-overrides-semver-range.html"><strong aria-hidden="true">51.</strong> Pin Overrides Semver Range</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/property-differs-from-value-group.html"><strong aria-hidden="true">52.</strong> Property Differs From Value Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/property-is-banned-by-value-group.html"><strong aria-hidden="true">53.</strong> Property Is Banned By Value Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/property-is-not-in-value-group.html"><strong aria-hidden="true">54.</strong> Property Is Not In Value Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/property-is-not-sorted-az.html"><strong aria-hidden="true">55.</strong> Property Is Not Sorted Az</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/refuse-to-ban-local.html"><strong aria-hidden="true">56.</strong> Refuse To Ban Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/refuse-to-catalog-local.html"><strong aria-hidden="true">57.</strong> Refuse To Catalog Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/refuse-to-pin-local.html"><strong aria-hidden="true">58.</strong> Refuse To Pin Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/refuse-to-snap-local.html"><strong aria-hidden="true">59.</strong> Refuse To Snap Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/repository-property-is-not-formatted.html"><strong aria-hidden="true">60.</strong> Repository Property Is Not Formatted</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/same-minor-has-major-mismatch.html"><strong aria-hidden="true">61.</strong> Same Minor Has Major Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/same-minor-mismatch.html"><strong aria-hidden="true">62.</strong> Same Minor Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/same-minor-overrides-semver-range-mismatch.html"><strong aria-hidden="true">63.</strong> Same Minor Overrides Semver Range Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/same-minor-overrides-semver-range.html"><strong aria-hidden="true">64.</strong> Same Minor Overrides Semver Range</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/same-range-mismatch.html"><strong aria-hidden="true">65.</strong> Same Range Mismatch</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/satisfies-highest-or-lowest-semver.html"><strong aria-hidden="true">66.</strong> Satisfies Highest Or Lowest Semver</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/satisfies-local.html"><strong aria-hidden="true">67.</strong> Satisfies Local</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/satisfies-same-minor-group.html"><strong aria-hidden="true">68.</strong> Satisfies Same Minor Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/satisfies-same-range-group.html"><strong aria-hidden="true">69.</strong> Satisfies Same Range Group</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/satisfies-snap-target.html"><strong aria-hidden="true">70.</strong> Satisfies Snap Target</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="status/semver-range-mismatch.html"><strong aria-hidden="true">71.</strong> Semver Range Mismatch</a></span></li><li class="chapter-item expanded "><li class="part-title">Reference</li></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="reference.html"><strong aria-hidden="true">72.</strong> Reference Overview</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="reference/dependency-types.html"><strong aria-hidden="true">72.1.</strong> Dependency Types</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="reference/glossary.html"><strong aria-hidden="true">72.2.</strong> Glossary</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="reference/specifier-types.html"><strong aria-hidden="true">72.3.</strong> Specifier Types</a></span></li></ol></li></ol>';
        // Set the current, active page, and reveal it if it's hidden
        let current_page = document.location.href.toString().split('#')[0].split('?')[0];
        if (current_page.endsWith('/')) {
            current_page += 'index.html';
        }
        const links = Array.prototype.slice.call(this.querySelectorAll('a'));
        const l = links.length;
        for (let i = 0; i < l; ++i) {
            const link = links[i];
            const href = link.getAttribute('href');
            if (href && !href.startsWith('#') && !/^(?:[a-z+]+:)?\/\//.test(href)) {
                link.href = path_to_root + href;
            }
            // The 'index' page is supposed to alias the first chapter in the book.
            // Check both with and without the '.html' suffix to be robust against pretty URLs
            if (link.href.replace(/\.html$/, '') === current_page.replace(/\.html$/, '')
                || i === 0
                && path_to_root === ''
                && current_page.endsWith('/index.html')) {
                link.classList.add('active');
                let parent = link.parentElement;
                while (parent) {
                    if (parent.tagName === 'LI' && parent.classList.contains('chapter-item')) {
                        parent.classList.add('expanded');
                    }
                    parent = parent.parentElement;
                }
            }
        }
        // Track and set sidebar scroll position
        this.addEventListener('click', e => {
            if (e.target.tagName === 'A') {
                const clientRect = e.target.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                sessionStorage.setItem('sidebar-scroll-offset', clientRect.top - sidebarRect.top);
            }
        }, { passive: true });
        const sidebarScrollOffset = sessionStorage.getItem('sidebar-scroll-offset');
        sessionStorage.removeItem('sidebar-scroll-offset');
        if (sidebarScrollOffset !== null) {
            // preserve sidebar scroll position when navigating via links within sidebar
            const activeSection = this.querySelector('.active');
            if (activeSection) {
                const clientRect = activeSection.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                const currentOffset = clientRect.top - sidebarRect.top;
                this.scrollTop += currentOffset - parseFloat(sidebarScrollOffset);
            }
        } else {
            // scroll sidebar to current active section when navigating via
            // 'next/previous chapter' buttons
            const activeSection = document.querySelector('#mdbook-sidebar .active');
            if (activeSection) {
                activeSection.scrollIntoView({ block: 'center' });
            }
        }
        // Toggle buttons
        const sidebarAnchorToggles = document.querySelectorAll('.chapter-fold-toggle');
        function toggleSection(ev) {
            ev.currentTarget.parentElement.parentElement.classList.toggle('expanded');
        }
        Array.from(sidebarAnchorToggles).forEach(el => {
            el.addEventListener('click', toggleSection);
        });
    }
}
window.customElements.define('mdbook-sidebar-scrollbox', MDBookSidebarScrollbox);


// ---------------------------------------------------------------------------
// Support for dynamically adding headers to the sidebar.

(function() {
    // This is used to detect which direction the page has scrolled since the
    // last scroll event.
    let lastKnownScrollPosition = 0;
    // This is the threshold in px from the top of the screen where it will
    // consider a header the "current" header when scrolling down.
    const defaultDownThreshold = 150;
    // Same as defaultDownThreshold, except when scrolling up.
    const defaultUpThreshold = 300;
    // The threshold is a virtual horizontal line on the screen where it
    // considers the "current" header to be above the line. The threshold is
    // modified dynamically to handle headers that are near the bottom of the
    // screen, and to slightly offset the behavior when scrolling up vs down.
    let threshold = defaultDownThreshold;
    // This is used to disable updates while scrolling. This is needed when
    // clicking the header in the sidebar, which triggers a scroll event. It
    // is somewhat finicky to detect when the scroll has finished, so this
    // uses a relatively dumb system of disabling scroll updates for a short
    // time after the click.
    let disableScroll = false;
    // Array of header elements on the page.
    let headers;
    // Array of li elements that are initially collapsed headers in the sidebar.
    // I'm not sure why eslint seems to have a false positive here.
    // eslint-disable-next-line prefer-const
    let headerToggles = [];
    // This is a debugging tool for the threshold which you can enable in the console.
    let thresholdDebug = false;

    // Updates the threshold based on the scroll position.
    function updateThreshold() {
        const scrollTop = window.pageYOffset || document.documentElement.scrollTop;
        const windowHeight = window.innerHeight;
        const documentHeight = document.documentElement.scrollHeight;

        // The number of pixels below the viewport, at most documentHeight.
        // This is used to push the threshold down to the bottom of the page
        // as the user scrolls towards the bottom.
        const pixelsBelow = Math.max(0, documentHeight - (scrollTop + windowHeight));
        // The number of pixels above the viewport, at least defaultDownThreshold.
        // Similar to pixelsBelow, this is used to push the threshold back towards
        // the top when reaching the top of the page.
        const pixelsAbove = Math.max(0, defaultDownThreshold - scrollTop);
        // How much the threshold should be offset once it gets close to the
        // bottom of the page.
        const bottomAdd = Math.max(0, windowHeight - pixelsBelow - defaultDownThreshold);
        let adjustedBottomAdd = bottomAdd;

        // Adjusts bottomAdd for a small document. The calculation above
        // assumes the document is at least twice the windowheight in size. If
        // it is less than that, then bottomAdd needs to be shrunk
        // proportional to the difference in size.
        if (documentHeight < windowHeight * 2) {
            const maxPixelsBelow = documentHeight - windowHeight;
            const t = 1 - pixelsBelow / Math.max(1, maxPixelsBelow);
            const clamp = Math.max(0, Math.min(1, t));
            adjustedBottomAdd *= clamp;
        }

        let scrollingDown = true;
        if (scrollTop < lastKnownScrollPosition) {
            scrollingDown = false;
        }

        if (scrollingDown) {
            // When scrolling down, move the threshold up towards the default
            // downwards threshold position. If near the bottom of the page,
            // adjustedBottomAdd will offset the threshold towards the bottom
            // of the page.
            const amountScrolledDown = scrollTop - lastKnownScrollPosition;
            const adjustedDefault = defaultDownThreshold + adjustedBottomAdd;
            threshold = Math.max(adjustedDefault, threshold - amountScrolledDown);
        } else {
            // When scrolling up, move the threshold down towards the default
            // upwards threshold position. If near the bottom of the page,
            // quickly transition the threshold back up where it normally
            // belongs.
            const amountScrolledUp = lastKnownScrollPosition - scrollTop;
            const adjustedDefault = defaultUpThreshold - pixelsAbove
                + Math.max(0, adjustedBottomAdd - defaultDownThreshold);
            threshold = Math.min(adjustedDefault, threshold + amountScrolledUp);
        }

        if (documentHeight <= windowHeight) {
            threshold = 0;
        }

        if (thresholdDebug) {
            const id = 'mdbook-threshold-debug-data';
            let data = document.getElementById(id);
            if (data === null) {
                data = document.createElement('div');
                data.id = id;
                data.style.cssText = `
                    position: fixed;
                    top: 50px;
                    right: 10px;
                    background-color: 0xeeeeee;
                    z-index: 9999;
                    pointer-events: none;
                `;
                document.body.appendChild(data);
            }
            data.innerHTML = `
                <table>
                  <tr><td>documentHeight</td><td>${documentHeight.toFixed(1)}</td></tr>
                  <tr><td>windowHeight</td><td>${windowHeight.toFixed(1)}</td></tr>
                  <tr><td>scrollTop</td><td>${scrollTop.toFixed(1)}</td></tr>
                  <tr><td>pixelsAbove</td><td>${pixelsAbove.toFixed(1)}</td></tr>
                  <tr><td>pixelsBelow</td><td>${pixelsBelow.toFixed(1)}</td></tr>
                  <tr><td>bottomAdd</td><td>${bottomAdd.toFixed(1)}</td></tr>
                  <tr><td>adjustedBottomAdd</td><td>${adjustedBottomAdd.toFixed(1)}</td></tr>
                  <tr><td>scrollingDown</td><td>${scrollingDown}</td></tr>
                  <tr><td>threshold</td><td>${threshold.toFixed(1)}</td></tr>
                </table>
            `;
            drawDebugLine();
        }

        lastKnownScrollPosition = scrollTop;
    }

    function drawDebugLine() {
        if (!document.body) {
            return;
        }
        const id = 'mdbook-threshold-debug-line';
        const existingLine = document.getElementById(id);
        if (existingLine) {
            existingLine.remove();
        }
        const line = document.createElement('div');
        line.id = id;
        line.style.cssText = `
            position: fixed;
            top: ${threshold}px;
            left: 0;
            width: 100vw;
            height: 2px;
            background-color: red;
            z-index: 9999;
            pointer-events: none;
        `;
        document.body.appendChild(line);
    }

    function mdbookEnableThresholdDebug() {
        thresholdDebug = true;
        updateThreshold();
        drawDebugLine();
    }

    window.mdbookEnableThresholdDebug = mdbookEnableThresholdDebug;

    // Updates which headers in the sidebar should be expanded. If the current
    // header is inside a collapsed group, then it, and all its parents should
    // be expanded.
    function updateHeaderExpanded(currentA) {
        // Add expanded to all header-item li ancestors.
        let current = currentA.parentElement;
        while (current) {
            if (current.tagName === 'LI' && current.classList.contains('header-item')) {
                current.classList.add('expanded');
            }
            current = current.parentElement;
        }
    }

    // Updates which header is marked as the "current" header in the sidebar.
    // This is done with a virtual Y threshold, where headers at or below
    // that line will be considered the current one.
    function updateCurrentHeader() {
        if (!headers || !headers.length) {
            return;
        }

        // Reset the classes, which will be rebuilt below.
        const els = document.getElementsByClassName('current-header');
        for (const el of els) {
            el.classList.remove('current-header');
        }
        for (const toggle of headerToggles) {
            toggle.classList.remove('expanded');
        }

        // Find the last header that is above the threshold.
        let lastHeader = null;
        for (const header of headers) {
            const rect = header.getBoundingClientRect();
            if (rect.top <= threshold) {
                lastHeader = header;
            } else {
                break;
            }
        }
        if (lastHeader === null) {
            lastHeader = headers[0];
            const rect = lastHeader.getBoundingClientRect();
            const windowHeight = window.innerHeight;
            if (rect.top >= windowHeight) {
                return;
            }
        }

        // Get the anchor in the summary.
        const href = '#' + lastHeader.id;
        const a = [...document.querySelectorAll('.header-in-summary')]
            .find(element => element.getAttribute('href') === href);
        if (!a) {
            return;
        }

        a.classList.add('current-header');

        updateHeaderExpanded(a);
    }

    // Updates which header is "current" based on the threshold line.
    function reloadCurrentHeader() {
        if (disableScroll) {
            return;
        }
        updateThreshold();
        updateCurrentHeader();
    }


    // When clicking on a header in the sidebar, this adjusts the threshold so
    // that it is located next to the header. This is so that header becomes
    // "current".
    function headerThresholdClick(event) {
        // See disableScroll description why this is done.
        disableScroll = true;
        setTimeout(() => {
            disableScroll = false;
        }, 100);
        // requestAnimationFrame is used to delay the update of the "current"
        // header until after the scroll is done, and the header is in the new
        // position.
        requestAnimationFrame(() => {
            requestAnimationFrame(() => {
                // Closest is needed because if it has child elements like <code>.
                const a = event.target.closest('a');
                const href = a.getAttribute('href');
                const targetId = href.substring(1);
                const targetElement = document.getElementById(targetId);
                if (targetElement) {
                    threshold = targetElement.getBoundingClientRect().bottom;
                    updateCurrentHeader();
                }
            });
        });
    }

    // Takes the nodes from the given head and copies them over to the
    // destination, along with some filtering.
    function filterHeader(source, dest) {
        const clone = source.cloneNode(true);
        clone.querySelectorAll('mark').forEach(mark => {
            mark.replaceWith(...mark.childNodes);
        });
        dest.append(...clone.childNodes);
    }

    // Scans page for headers and adds them to the sidebar.
    document.addEventListener('DOMContentLoaded', function() {
        const activeSection = document.querySelector('#mdbook-sidebar .active');
        if (activeSection === null) {
            return;
        }

        const main = document.getElementsByTagName('main')[0];
        headers = Array.from(main.querySelectorAll('h2, h3, h4, h5, h6'))
            .filter(h => h.id !== '' && h.children.length && h.children[0].tagName === 'A');

        if (headers.length === 0) {
            return;
        }

        // Build a tree of headers in the sidebar.

        const stack = [];

        const firstLevel = parseInt(headers[0].tagName.charAt(1));
        for (let i = 1; i < firstLevel; i++) {
            const ol = document.createElement('ol');
            ol.classList.add('section');
            if (stack.length > 0) {
                stack[stack.length - 1].ol.appendChild(ol);
            }
            stack.push({level: i + 1, ol: ol});
        }

        // The level where it will start folding deeply nested headers.
        const foldLevel = 3;

        for (let i = 0; i < headers.length; i++) {
            const header = headers[i];
            const level = parseInt(header.tagName.charAt(1));

            const currentLevel = stack[stack.length - 1].level;
            if (level > currentLevel) {
                // Begin nesting to this level.
                for (let nextLevel = currentLevel + 1; nextLevel <= level; nextLevel++) {
                    const ol = document.createElement('ol');
                    ol.classList.add('section');
                    const last = stack[stack.length - 1];
                    const lastChild = last.ol.lastChild;
                    // Handle the case where jumping more than one nesting
                    // level, which doesn't have a list item to place this new
                    // list inside of.
                    if (lastChild) {
                        lastChild.appendChild(ol);
                    } else {
                        last.ol.appendChild(ol);
                    }
                    stack.push({level: nextLevel, ol: ol});
                }
            } else if (level < currentLevel) {
                while (stack.length > 1 && stack[stack.length - 1].level > level) {
                    stack.pop();
                }
            }

            const li = document.createElement('li');
            li.classList.add('header-item');
            li.classList.add('expanded');
            if (level < foldLevel) {
                li.classList.add('expanded');
            }
            const span = document.createElement('span');
            span.classList.add('chapter-link-wrapper');
            const a = document.createElement('a');
            span.appendChild(a);
            a.href = '#' + header.id;
            a.classList.add('header-in-summary');
            filterHeader(header.children[0], a);
            a.addEventListener('click', headerThresholdClick);
            const nextHeader = headers[i + 1];
            if (nextHeader !== undefined) {
                const nextLevel = parseInt(nextHeader.tagName.charAt(1));
                if (nextLevel > level && level >= foldLevel) {
                    const toggle = document.createElement('a');
                    toggle.classList.add('chapter-fold-toggle');
                    toggle.classList.add('header-toggle');
                    toggle.addEventListener('click', () => {
                        li.classList.toggle('expanded');
                    });
                    const toggleDiv = document.createElement('div');
                    toggleDiv.textContent = '❱';
                    toggle.appendChild(toggleDiv);
                    span.appendChild(toggle);
                    headerToggles.push(li);
                }
            }
            li.appendChild(span);

            const currentParent = stack[stack.length - 1];
            currentParent.ol.appendChild(li);
        }

        const onThisPage = document.createElement('div');
        onThisPage.classList.add('on-this-page');
        onThisPage.append(stack[0].ol);
        const activeItemSpan = activeSection.parentElement;
        activeItemSpan.after(onThisPage);
    });

    document.addEventListener('DOMContentLoaded', reloadCurrentHeader);
    document.addEventListener('scroll', reloadCurrentHeader, { passive: true });
})();


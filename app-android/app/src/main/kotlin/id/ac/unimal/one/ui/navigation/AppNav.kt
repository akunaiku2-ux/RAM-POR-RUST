package id.ac.unimal.one.ui.navigation

import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AccountCircle
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Create
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import id.ac.unimal.one.R
import id.ac.unimal.one.core.StateStore
import id.ac.unimal.one.ui.screens.AcademicToolsScreen
import id.ac.unimal.one.ui.screens.HomeScreen
import id.ac.unimal.one.ui.screens.PdfViewerScreen
import id.ac.unimal.one.ui.screens.PortalScreen
import id.ac.unimal.one.ui.screens.RamaDetailScreen
import id.ac.unimal.one.ui.screens.RamaScreen
import id.ac.unimal.one.ui.screens.SettingsScreen
import id.ac.unimal.one.ui.viewmodel.AppViewModel
import id.ac.unimal.one.ui.viewmodel.HomeViewModel
import id.ac.unimal.one.ui.viewmodel.PortalViewModel
import id.ac.unimal.one.ui.viewmodel.RamaViewModel
import id.ac.unimal.one.ui.viewmodel.SettingsViewModel
import id.ac.unimal.one.ui.viewmodel.ToolsViewModel

private data class TabDestination(
    val route: String,
    val labelRes: Int,
    val icon: androidx.compose.ui.graphics.vector.ImageVector,
)

private val TABS = listOf(
    TabDestination("home", R.string.nav_home, Icons.Filled.Home),
    TabDestination("portal", R.string.nav_portal, Icons.Filled.AccountCircle),
    TabDestination("rama", R.string.nav_rama, Icons.Filled.Search),
    TabDestination("tools", R.string.nav_tools, Icons.Filled.Create),
    TabDestination("settings", R.string.nav_settings, Icons.Filled.Settings),
)

/**
 * Scaffold utama dengan NavigationBar 5 tab (BAB 6.2). ViewModel dibuat di
 * level ini (owner aktivitas) agar state RAMA list/detail berbagi instance.
 */
@Composable
fun MainScaffold(
    store: StateStore,
    onThemeChanged: (String) -> Unit,
    onDynamicColorChanged: (Boolean) -> Unit,
    onFlagSecureChanged: (Boolean) -> Unit,
    onLanguageChanged: (String) -> Unit,
) {
    val navController = rememberNavController()
    val appVm: AppViewModel = viewModel()
    val homeVm: HomeViewModel = viewModel()
    val portalVm: PortalViewModel = viewModel()
    val ramaVm: RamaViewModel = viewModel()
    val toolsVm: ToolsViewModel = viewModel()
    val settingsVm: SettingsViewModel = viewModel()

    var pdfPath by remember { mutableStateOf<String?>(null) }

    val backStackEntry by navController.currentBackStackEntryAsState()
    val currentRoute = backStackEntry?.destination?.route
    val showBottomBar = TABS.any { it.route == currentRoute }

    Scaffold(
        bottomBar = {
            if (showBottomBar) {
                NavigationBar {
                    TABS.forEach { tab ->
                        val selected = currentRoute == tab.route ||
                            backStackEntry?.destination?.hierarchy?.any { it.route == tab.route } == true
                        NavigationBarItem(
                            selected = selected,
                            onClick = {
                                navController.navigate(tab.route) {
                                    popUpTo(navController.graph.findStartDestination().id) {
                                        saveState = true
                                    }
                                    launchSingleTop = true
                                    restoreState = true
                                }
                            },
                            icon = {
                                Icon(
                                    imageVector = tab.icon,
                                    contentDescription = stringResource(tab.labelRes),
                                )
                            },
                            label = { Text(stringResource(tab.labelRes)) },
                        )
                    }
                }
            }
        },
    ) { innerPadding ->
        NavHost(
            navController = navController,
            startDestination = "home",
            modifier = Modifier.padding(innerPadding),
        ) {
            composable("home") {
                HomeScreen(
                    homeVm = homeVm,
                    appVm = appVm,
                    onOpenPortal = { navController.navigate("portal") },
                    onOpenRama = { navController.navigate("rama") },
                    onOpenTools = { navController.navigate("tools") },
                )
            }
            composable("portal") {
                PortalScreen(portalVm = portalVm, store = store)
            }
            composable("rama") {
                RamaScreen(
                    ramaVm = ramaVm,
                    appVm = appVm,
                    onOpenDetail = { navController.navigate("ramaDetail") },
                )
            }
            composable("ramaDetail") {
                RamaDetailScreen(
                    detailId = ramaVm.detail?.oaiIdentifier,
                    onEnsureDetail = { id -> ramaVm.loadDetail(id) },
                    ramaVm = ramaVm,
                    appVm = appVm,
                    onBack = { navController.popBackStack() },
                    onOpenPdf = { path ->
                        pdfPath = path
                        navController.navigate("pdf")
                    },
                    onAdvisor = { displayName ->
                        ramaVm.applyAdvisorQuery(displayName)
                        navController.popBackStack("rama", false)
                    },
                )
            }
            composable("pdf") {
                val path = pdfPath
                if (path != null) {
                    PdfViewerScreen(path = path, onBack = { navController.popBackStack() })
                } else {
                    Text(stringResource(R.string.empty_generic))
                }
            }
            composable("tools") {
                AcademicToolsScreen(toolsVm = toolsVm, appVm = appVm)
            }
            composable("settings") {
                SettingsScreen(
                    settingsVm = settingsVm,
                    store = store,
                    onThemeChanged = onThemeChanged,
                    onDynamicColorChanged = onDynamicColorChanged,
                    onFlagSecureChanged = onFlagSecureChanged,
                    onLanguageChanged = onLanguageChanged,
                )
            }
        }
    }
}

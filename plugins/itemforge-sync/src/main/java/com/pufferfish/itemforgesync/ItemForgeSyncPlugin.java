package com.pufferfish.itemforgesync;

import org.bukkit.Bukkit;
import org.bukkit.ChatColor;
import org.bukkit.command.Command;
import org.bukkit.command.CommandSender;
import org.bukkit.command.TabCompleter;
import org.bukkit.configuration.ConfigurationSection;
import org.bukkit.configuration.InvalidConfigurationException;
import org.bukkit.configuration.file.YamlConfiguration;
import org.bukkit.plugin.PluginManager;
import org.bukkit.plugin.java.JavaPlugin;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

public final class ItemForgeSyncPlugin extends JavaPlugin implements TabCompleter {

    private static final String PREFIX = ChatColor.GOLD + "[ItemForgeSync] " + ChatColor.RESET;
    private File importDir;
    private File processedDir;
    private File backupRoot;

    @Override
    public void onEnable() {
        saveDefaultConfig();
        importDir = new File(getDataFolder(), "import");
        processedDir = new File(getDataFolder(), "processed");
        backupRoot = new File(getDataFolder(), "backups");
        if (!importDir.exists()) {
            importDir.mkdirs();
        }
        if (!processedDir.exists()) {
            processedDir.mkdirs();
        }
        if (!backupRoot.exists()) {
            backupRoot.mkdirs();
        }
        if (getCommand("ifimport") != null) {
            getCommand("ifimport").setTabCompleter(this);
        }

        if (getConfig().getBoolean("auto-watch", true)) {
            long intervalTicks = Math.max(20L, getConfig().getLong("watch-interval-seconds", 3L) * 20L);
            Bukkit.getScheduler().runTaskTimer(this, this::pollAutoWatch, intervalTicks, intervalTicks);
            getLogger().info("Auto-Watch enabled (every " + (intervalTicks / 20L)
                    + "s). Drop .ifpack.yml into plugins/ItemForgeSync/import/ for automatic apply & reload.");
        } else {
            getLogger().info("Ready. Drop .ifpack.yml files into plugins/ItemForgeSync/import/ and run /ifimport <name>");
        }
    }

    private void pollAutoWatch() {
        File[] files = importDir.listFiles((dir, name) -> name.endsWith(".ifpack.yml"));
        if (files == null || files.length == 0) {
            return;
        }
        Arrays.sort(files);
        boolean anyImported = false;
        for (File packFile : files) {
            try {
                ImportStats stats = applyPack(packFile);
                File moved = new File(processedDir, stats.backupFolder + "_" + packFile.getName());
                Files.move(packFile.toPath(), moved.toPath(), StandardCopyOption.REPLACE_EXISTING);
                getLogger().info("[Auto-Watch] Imported '" + stats.packName + "': "
                        + stats.items + " items, " + stats.mlSkills + " ML skills, "
                        + stats.mmSkills + " MM skills (backup: " + stats.backupFolder + ")");
                anyImported = true;
            } catch (Exception ex) {
                getLogger().severe("[Auto-Watch] Failed to import " + packFile.getName() + ": " + ex.getMessage());
            }
        }
        if (anyImported && getConfig().getBoolean("auto-reload", true)) {
            scheduleOrderedReload(Bukkit.getConsoleSender());
        }
    }

    @Override
    public boolean onCommand(CommandSender sender, Command command, String label, String[] args) {
        if (!sender.hasPermission("itemforgesync.admin")) {
            sender.sendMessage(PREFIX + ChatColor.RED + "You do not have permission.");
            return true;
        }

        if (command.getName().equalsIgnoreCase("iflist")) {
            List<String> packs = listPackNames();
            if (packs.isEmpty()) {
                sender.sendMessage(PREFIX + ChatColor.GRAY + "No .ifpack.yml files found in plugins/ItemForgeSync/import/");
            } else {
                sender.sendMessage(PREFIX + ChatColor.GREEN + "Available packs (" + packs.size() + "): "
                        + ChatColor.WHITE + String.join(", ", packs));
            }
            return true;
        }

        if (command.getName().equalsIgnoreCase("ifimport")) {
            if (args.length < 1) {
                sender.sendMessage(PREFIX + ChatColor.YELLOW + "Usage: /ifimport <pack-name> [--no-reload]");
                return true;
            }
            String rawName = args[0];
            boolean noReload = args.length >= 2 && args[1].equalsIgnoreCase("--no-reload");
            File packFile = resolvePackFile(rawName);
            if (packFile == null || !packFile.exists()) {
                sender.sendMessage(PREFIX + ChatColor.RED + "Pack not found: " + rawName);
                return true;
            }

            try {
                ImportStats stats = applyPack(packFile);
                sender.sendMessage(PREFIX + ChatColor.GREEN + "Imported '" + stats.packName + "': "
                        + stats.items + " items, "
                        + stats.mlSkills + " MythicLib skills, "
                        + stats.mmSkills + " MythicMobs skills, "
                        + stats.tiers + " tiers, "
                        + stats.sets + " sets.");
                sender.sendMessage(PREFIX + ChatColor.GRAY + "Backup saved to: " + stats.backupFolder);

                if (!noReload) {
                    scheduleOrderedReload(sender);
                }
            } catch (Exception ex) {
                sender.sendMessage(PREFIX + ChatColor.RED + "Import failed: " + ex.getMessage());
                getLogger().severe("Failed to import pack " + packFile.getName() + ": " + ex.getMessage());
            }
            return true;
        }

        return false;
    }

    @Override
    public List<String> onTabComplete(CommandSender sender, Command command, String alias, String[] args) {
        if (command.getName().equalsIgnoreCase("ifimport")) {
            if (args.length == 1) {
                String prefix = args[0].toLowerCase(Locale.ROOT);
                List<String> out = new ArrayList<>();
                for (String p : listPackNames()) {
                    if (p.toLowerCase(Locale.ROOT).startsWith(prefix)) {
                        out.add(p);
                    }
                }
                return out;
            }
            if (args.length == 2) {
                return Collections.singletonList("--no-reload");
            }
        }
        return Collections.emptyList();
    }

    private List<String> listPackNames() {
        File[] files = importDir.listFiles((dir, name) -> name.endsWith(".ifpack.yml") || name.endsWith(".yml"));
        if (files == null) {
            return Collections.emptyList();
        }
        List<String> names = new ArrayList<>();
        for (File f : files) {
            names.add(f.getName().replace(".ifpack.yml", "").replace(".yml", ""));
        }
        Collections.sort(names);
        return names;
    }

    private File resolvePackFile(String rawName) {
        for (String candidate : Arrays.asList(rawName, rawName + ".ifpack.yml", rawName + ".yml")) {
            File f = new File(importDir, candidate);
            if (f.exists() && f.isFile()) {
                return f;
            }
        }
        return null;
    }

    private static final char SAFE_SEP = '\u001F';

    private YamlConfiguration loadSafeYaml(File file) throws IOException, InvalidConfigurationException {
        YamlConfiguration cfg = new YamlConfiguration();
        cfg.options().pathSeparator(SAFE_SEP);
        if (file.exists()) {
            cfg.load(file);
        }
        return cfg;
    }

    private Object detachValue(Object val) {
        if (val instanceof ConfigurationSection sec) {
            Map<String, Object> map = new LinkedHashMap<>();
            for (String k : sec.getKeys(false)) {
                // MMOItems 6.10+ rejects legacy 'hide-flags' during postLoad; map safely to 'hide-enchants'
                if (k.equalsIgnoreCase("hide-flags")) {
                    map.put("hide-enchants", detachValue(sec.get(k)));
                    continue;
                }
                map.put(k, detachValue(sec.get(k)));
            }
            return map;
        }
        if (val instanceof List<?> list) {
            List<Object> out = new ArrayList<>(list.size());
            for (Object elem : list) {
                out.add(detachValue(elem));
            }
            return out;
        }
        return val;
    }

    private ImportStats applyPack(File packFile) throws IOException, InvalidConfigurationException {
        YamlConfiguration pack = loadSafeYaml(packFile);
        String packName = pack.getString("pack_name", packFile.getName());

        File pluginsDir = getDataFolder().getParentFile();
        String stamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss"));
        File backupDir = new File(backupRoot, stamp + "_" + packName.replaceAll("[^a-zA-Z0-9_-]", "_"));
        backupDir.mkdirs();

        ImportStats stats = new ImportStats();
        stats.packName = packName;
        stats.backupFolder = backupDir.getName();

        // 1. Merge Tiers -> plugins/MMOItems/item-tiers.yml
        ConfigurationSection tiers = pack.getConfigurationSection("tiers");
        if (tiers != null) {
            File target = new File(pluginsDir, "MMOItems/item-tiers.yml");
            stats.tiers = mergeSectionIntoYaml(target, tiers, backupDir, "MMOItems/item-tiers.yml");
        }

        // 2. Merge Sets -> plugins/MMOItems/item-sets.yml
        ConfigurationSection sets = pack.getConfigurationSection("sets");
        if (sets != null) {
            File target = new File(pluginsDir, "MMOItems/item-sets.yml");
            stats.sets = mergeSectionIntoYaml(target, sets, backupDir, "MMOItems/item-sets.yml");
        }

        // 3. Write MythicMobs skills -> plugins/MythicMobs/Skills/<file>
        ConfigurationSection mmSkills = pack.getConfigurationSection("mythicmobs_skills");
        if (mmSkills != null) {
            for (String fileName : mmSkills.getKeys(false)) {
                String content = mmSkills.getString(fileName);
                if (content != null) {
                    File target = new File(pluginsDir, "MythicMobs/Skills/" + fileName);
                    writeRawWithBackup(target, content, backupDir, "MythicMobs/Skills/" + fileName);
                    stats.mmSkills++;
                }
            }
        }

        // 4. Write MythicLib skills -> plugins/MythicLib/skill/<file>
        ConfigurationSection mlSkills = pack.getConfigurationSection("mythiclib_skills");
        if (mlSkills != null) {
            for (String fileName : mlSkills.getKeys(false)) {
                String content = mlSkills.getString(fileName);
                if (content != null) {
                    String normalized = ensureMythicLibSectionFormat(fileName, content);
                    File target = new File(pluginsDir, "MythicLib/skill/" + fileName);
                    writeRawWithBackup(target, normalized, backupDir, "MythicLib/skill/" + fileName);
                    stats.mlSkills++;
                }
            }
        }

        // 5. Merge MMOItems -> plugins/MMOItems/item/<type>.yml (preserves untouched items)
        ConfigurationSection mmoitems = pack.getConfigurationSection("mmoitems");
        if (mmoitems != null) {
            for (String itemType : mmoitems.getKeys(false)) {
                ConfigurationSection itemsSec = mmoitems.getConfigurationSection(itemType);
                if (itemsSec == null) {
                    continue;
                }
                String rel = "MMOItems/item/" + itemType.toLowerCase(Locale.ROOT) + ".yml";
                File target = new File(pluginsDir, rel);
                stats.items += mergeSectionIntoYaml(target, itemsSec, backupDir, rel);
            }
        }

        return stats;
    }

    private int mergeSectionIntoYaml(File target, ConfigurationSection incoming, File backupDir, String relPath)
            throws IOException, InvalidConfigurationException {
        backupIfExists(target, backupDir, relPath);
        if (target.getParentFile() != null) {
            target.getParentFile().mkdirs();
        }
        YamlConfiguration existing = loadSafeYaml(target);
        int count = 0;
        for (String key : incoming.getKeys(false)) {
            existing.set(key, detachValue(incoming.get(key)));
            count++;
        }
        existing.save(target);
        return count;
    }

    private void writeRawWithBackup(File target, String content, File backupDir, String relPath) throws IOException {
        backupIfExists(target, backupDir, relPath);
        if (target.getParentFile() != null) {
            target.getParentFile().mkdirs();
        }
        Files.writeString(target.toPath(), content, StandardCharsets.UTF_8);
    }

    private void backupIfExists(File target, File backupDir, String relPath) throws IOException {
        if (!target.exists()) {
            return;
        }
        File dst = new File(backupDir, relPath);
        if (dst.getParentFile() != null) {
            dst.getParentFile().mkdirs();
        }
        Files.copy(target.toPath(), dst.toPath(), StandardCopyOption.REPLACE_EXISTING);
    }

    /**
     * Ensures MythicLib skill YAML uses official `<SKILL_ID>:` root section format.
     * If an older flat file (`mythicmobs-skill-id:` at root) is encountered, wraps it automatically.
     */
    private String ensureMythicLibSectionFormat(String fileName, String content) {
        String trimmed = content.trim();
        boolean looksFlat = trimmed.startsWith("mythicmobs-skill-id:")
                || trimmed.startsWith("name:")
                || trimmed.startsWith("modifiers:")
                || trimmed.startsWith("source:");
        if (!looksFlat) {
            return content;
        }
        String stem = fileName.replaceAll("\\.(yml|yaml)$", "")
                .toUpperCase(Locale.ROOT)
                .replace('-', '_');
        StringBuilder sb = new StringBuilder();
        sb.append(stem).append(":\n");
        for (String line : content.split("\\r?\\n")) {
            sb.append("  ").append(line).append("\n");
        }
        return sb.toString();
    }

    /**
     * Reloads plugins in strict dependency order:
     * MythicMobs -> MythicLib -> MMOItems skills -> MMOItems items.
     */
    private void scheduleOrderedReload(CommandSender sender) {
        PluginManager pm = Bukkit.getPluginManager();
        long delay = 0L;

        if (pm.isPluginEnabled("MythicMobs")) {
            Bukkit.getScheduler().runTaskLater(this, () -> {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "mm reload");
                sender.sendMessage(PREFIX + ChatColor.AQUA + "[1/4] Reloaded MythicMobs.");
            }, delay);
            delay += 25L;
        }
        if (pm.isPluginEnabled("MythicLib")) {
            Bukkit.getScheduler().runTaskLater(this, () -> {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "mythiclib reload");
                sender.sendMessage(PREFIX + ChatColor.AQUA + "[2/4] Reloaded MythicLib.");
            }, delay);
            delay += 25L;
        }
        if (pm.isPluginEnabled("MMOItems")) {
            Bukkit.getScheduler().runTaskLater(this, () -> {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "mi reload skills");
                sender.sendMessage(PREFIX + ChatColor.AQUA + "[3/4] Reloaded MMOItems skills.");
            }, delay);
            delay += 25L;
            Bukkit.getScheduler().runTaskLater(this, () -> {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "mi reload");
                sender.sendMessage(PREFIX + ChatColor.GREEN + "[4/4] Reloaded MMOItems. Ready in-game!");
            }, delay);
        }
    }

    private static final class ImportStats {
        String packName;
        String backupFolder;
        int items;
        int mlSkills;
        int mmSkills;
        int tiers;
        int sets;
    }
}

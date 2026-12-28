//! Played Pauper permanents. Check the affected object, payment, and source removal.
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[track_caller]
pub(super) fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    if Card::from_name(name)
        .unwrap()
        .info()
        .mana_cost
        .contains('/')
    {
        act(g, Action::AnnounceCast { card: id });
        let cost = g.observe(P).cost_choices[0].index;
        act(g, Action::ChooseSpellCost { cost });
        choose_targets(g, &target.into_iter().collect::<Vec<_>>());
        pay(g);
    } else {
        cast(g, id, target);
    }
    settle(g);
    assert!(g.on_battlefield(id), "{name}");
    id
}

#[track_caller]
pub(super) fn activate(g: &mut Game, id: CardId, ability: u16, target: Option<Target>) {
    announce_activation(g, id, ability);
    if let Some(t) = target {
        choose_targets(g, &[t]);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

#[test]
fn auras_apply_printed_bonuses_and_lose_them_on_departure() {
    for (name, power, toughness, keyword, flash, draws, life_change) in [
        ("Boon of Emrakul", 3, -3, Keywords::NONE, false, 0, 0),
        ("Clinging Darkness", -4, -1, Keywords::NONE, false, 0, 0),
        ("Defensive Stance", -1, 1, Keywords::NONE, false, 0, 0),
        ("Feast of the Unicorn", 4, 0, Keywords::NONE, false, 0, 0),
        ("Flight", 0, 0, Keywords::FLYING, false, 0, 0),
        ("Hero's Resolve", 1, 5, Keywords::NONE, false, 0, 0),
        ("Holy Strength", 1, 2, Keywords::NONE, false, 0, 0),
        ("Pin to the Earth", -6, 0, Keywords::NONE, false, 0, 0),
        ("Sangrite Backlash", 3, -3, Keywords::NONE, false, 0, 0),
        ("Sensory Deprivation", -3, 0, Keywords::NONE, false, 0, 0),
        ("Siegecraft", 2, 4, Keywords::NONE, false, 0, 0),
        ("Torment", -3, 0, Keywords::NONE, false, 0, 0),
        ("Twisted Experiment", 3, -1, Keywords::NONE, false, 0, 0),
        ("Unholy Strength", 2, 1, Keywords::NONE, false, 0, 0),
        ("Weakness", -2, -1, Keywords::NONE, false, 0, 0),
        (
            "Weight of the Underworld",
            -3,
            -2,
            Keywords::NONE,
            false,
            0,
            0,
        ),
        ("Chant of the Skifsang", -13, 0, Keywords::NONE, false, 0, 0),
        ("Primal Frenzy", 0, 0, Keywords::TRAMPLE, false, 0, 0),
        ("Guard Duty", 0, 0, Keywords::DEFENDER, false, 0, 0),
        ("Eternal Warrior", 0, 0, Keywords::VIGILANCE, false, 0, 0),
        ("Buoyancy", 0, 0, Keywords::FLYING, true, 0, 0),
        ("Feebleness", -2, -1, Keywords::NONE, true, 0, 0),
        ("Greel's Caress", -3, 0, Keywords::NONE, true, 0, 0),
        ("Maggot Therapy", 2, -2, Keywords::NONE, true, 0, 0),
        ("Torpor Dust", -3, 0, Keywords::NONE, true, 0, 0),
        (
            "Messenger's Speed",
            0,
            0,
            Keywords::TRAMPLE.union(Keywords::HASTE),
            false,
            0,
            0,
        ),
        (
            "Zephyr Net",
            0,
            0,
            Keywords::DEFENDER.union(Keywords::FLYING),
            false,
            0,
            0,
        ),
        ("Goblin War Paint", 2, 2, Keywords::HASTE, false, 0, 0),
        ("Primal Visitation", 3, 3, Keywords::HASTE, false, 0, 0),
        ("Swashbuckling", 2, 2, Keywords::HASTE, false, 0, 0),
        ("Madcap Skills", 3, 0, Keywords::MENACE, false, 0, 0),
        ("Magefire Wings", 2, 0, Keywords::FLYING, false, 0, 0),
        ("Nimbus Wings", 1, 2, Keywords::FLYING, false, 0, 0),
        ("One With the Wind", 2, 2, Keywords::FLYING, false, 0, 0),
        ("Spectral Flight", 2, 2, Keywords::FLYING, false, 0, 0),
        ("Wings of Hope", 1, 3, Keywords::FLYING, false, 0, 0),
        ("Mark of the Vampire", 2, 2, Keywords::LIFELINK, false, 0, 0),
        (
            "Guildscorn Ward",
            0,
            0,
            Keywords::PROTECTION_MULTICOLORED,
            false,
            0,
            0,
        ),
        ("Tiger Claws", 1, 1, Keywords::TRAMPLE, true, 0, 0),
        ("Flaming Sword", 1, 0, Keywords::FIRST_STRIKE, true, 0, 0),
        (
            "Mask of Law and Grace",
            0,
            0,
            Keywords::PROTECTION_BLACK.union(Keywords::PROTECTION_RED),
            false,
            0,
            0,
        ),
        (
            "Gift of Orzhova",
            1,
            1,
            Keywords::FLYING.union(Keywords::LIFELINK),
            false,
            0,
            0,
        ),
        (
            "Asha's Favor",
            0,
            0,
            Keywords::FLYING.union(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE)),
            false,
            0,
            0,
        ),
        (
            "Shield of Duty and Reason",
            0,
            0,
            Keywords::PROTECTION_GREEN.union(Keywords::PROTECTION_BLUE),
            false,
            0,
            0,
        ),
        ("Chosen by Heliod", 0, 2, Keywords::NONE, false, 1, 0),
        ("Scavenged Weaponry", 1, 1, Keywords::NONE, false, 1, 0),
        ("Scourgemark", 1, 0, Keywords::NONE, false, 1, 0),
        ("Flight of Fancy", 0, 0, Keywords::FLYING, false, 2, 0),
        ("Dark Favor", 3, 1, Keywords::NONE, false, 0, -1),
        ("Divine Favor", 1, 3, Keywords::NONE, false, 0, 3),
        ("Vigilance", 0, 0, Keywords::VIGILANCE, false, 0, 0),
        ("Riot Spikes", 2, -1, Keywords::NONE, false, 0, 0),
        ("Mantle of Webs", 1, 3, Keywords::REACH, false, 0, 0),
        ("Imposing Visage", 0, 0, Keywords::MENACE, false, 0, 0),
        ("Marked by Honor", 2, 2, Keywords::VIGILANCE, false, 0, 0),
        (
            "Cartouche of Knowledge",
            1,
            1,
            Keywords::FLYING,
            false,
            1,
            0,
        ),
        ("Gift of Granite", 0, 2, Keywords::NONE, true, 0, 0),
        ("Furious Strength", 2, 2, Keywords::MENACE, false, 0, 0),
        ("Frog Tongue", 0, 0, Keywords::REACH, false, 1, 0),
        ("Lifelink", 0, 0, Keywords::LIFELINK, false, 0, 0),
        (
            "Lightning Talons",
            3,
            0,
            Keywords::FIRST_STRIKE,
            false,
            0,
            0,
        ),
        ("Aspect of Gorgon", 1, 3, Keywords::DEATHTOUCH, false, 0, 0),
        ("Reflexes", 0, 0, Keywords::FIRST_STRIKE, false, 0, 0),
    ] {
        let mut g = scenario(P);
        let owner = if name == "Cartouche of Knowledge" {
            P
        } else {
            Q
        };
        let unit = put(&mut g, owner, "Ancient Brontodon", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(
            g.object_view(aura).attached_to,
            Some(g.object_ref(unit)),
            "{name}"
        );
        assert_eq!(g.keywords(aura).contains(Keywords::FLASH), flash, "{name}");
        assert_eq!(g.keywords(unit), keyword, "{name}");
        assert_eq!(stats(&g, unit), (9 + power, 9 + toughness), "{name}");
        assert_eq!(g.state.players[P.index()].life, 20 + life_change, "{name}");
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            draws,
            "{name}"
        );
        g.move_object(aura, Zone::Exile);
        assert_eq!(stats(&g, unit), (9, 9), "{name}");
        assert_eq!(g.keywords(unit), Keywords::NONE, "{name}");
    }
}

#[test]
fn equipment_requires_the_right_payment_and_moves_its_bonus() {
    for (name, price, power, toughness, keyword, all_types) in [
        ("Accorder's Shield", 3, 0, 3, Keywords::VIGILANCE, false),
        (
            "Bladed Pinions",
            2,
            0,
            0,
            Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            false,
        ),
        ("Blight Sickle", 2, 1, 0, Keywords::WITHER, false),
        ("Bone Saw", 1, 1, 0, Keywords::NONE, false),
        ("Bonesplitter", 1, 2, 0, Keywords::NONE, false),
        ("Cathar's Shield", 3, 0, 3, Keywords::VIGILANCE, false),
        (
            "Cloak of the Bat",
            2,
            0,
            0,
            Keywords::FLYING.union(Keywords::HASTE),
            false,
        ),
        ("Cobbled Wings", 1, 0, 0, Keywords::FLYING, false),
        ("Darksteel Axe", 2, 2, 0, Keywords::NONE, false),
        (
            "Fleetfeather Sandals",
            2,
            0,
            0,
            Keywords::FLYING.union(Keywords::HASTE),
            false,
        ),
        (
            "Haunted Cloak",
            1,
            0,
            0,
            Keywords::VIGILANCE.union(Keywords::TRAMPLE.union(Keywords::HASTE)),
            false,
        ),
        ("Neurok Hoversail", 2, 0, 0, Keywords::FLYING, false),
        ("Riot Gear", 2, 1, 2, Keywords::NONE, false),
        ("Slagwurm Armor", 3, 0, 6, Keywords::NONE, false),
        ("Spidersilk Net", 2, 0, 2, Keywords::REACH, false),
        ("Vulshok Battlegear", 3, 3, 3, Keywords::NONE, false),
        ("Vulshok Morningstar", 2, 2, 2, Keywords::NONE, false),
        ("Amorphous Axe", 3, 3, 0, Keywords::NONE, true),
        ("Runed Stalactite", 2, 1, 1, Keywords::NONE, true),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let equipment = play(&mut g, name, None);
        assert_eq!(
            g.keywords(equipment).contains(Keywords::INDESTRUCTIBLE),
            name == "Darksteel Axe"
        );
        g.state.players[0].mana = [0, 0, 0, 0, 0, 2 * price];
        activate(&mut g, equipment, 0, Some(Target::Card(first)));
        assert_eq!(g.state.players[0].mana[5], price, "{name}");
        assert_eq!(stats(&g, first), (3 + power, 3 + toughness), "{name}");
        assert_eq!(g.keywords(first), keyword, "{name}");
        assert_eq!(g.has_subtype(first, "Angel"), all_types, "{name}");
        activate(&mut g, equipment, 0, Some(Target::Card(second)));
        assert_eq!(g.state.players[0].mana[5], 0, "{name}");
        assert_eq!(stats(&g, second), (2 + power, 2 + toughness), "{name}");
        assert_eq!(g.keywords(second), keyword, "{name}");
        assert_eq!(g.has_subtype(second, "Elf"), all_types, "{name}");
        assert_eq!(stats(&g, first), (3, 3), "{name}");
        assert_eq!(g.keywords(first), Keywords::NONE, "{name}");
        assert!(!g.has_subtype(first, "Angel"));
    }
}

pub(super) fn pool(symbols: &str) -> Mana {
    let mut output = [0; 6];
    for c in symbols.chars() {
        output["WUBRGC".find(c).unwrap()] += 1;
    }
    output
}

pub(super) fn produce(g: &mut Game, id: CardId, production: Mana) {
    let action = g
        .legal_actions()
        .into_iter()
        .find(|a| match a {
            Action::AnnounceMana {
                card,
                production: p,
                ..
            }
            | Action::ActivateMana {
                card,
                production: p,
                ..
            } => *card == id && *p == production,
            _ => false,
        })
        .unwrap_or_else(|| {
            panic!(
                "missing {production:?} for {}",
                g.object_view(id).card.name()
            )
        });
    apply_raw_and_index(g, action);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

#[test]
fn artifact_mana_filters_costs_and_color_choices() {
    for (name, colors, price, together, tapped, sacrifice) in [
        ("Azorius Signet", "WU", 1, true, false, false),
        ("Dimir Signet", "UB", 1, true, false, false),
        ("Rakdos Signet", "BR", 1, true, false, false),
        ("Gruul Signet", "RG", 1, true, false, false),
        ("Selesnya Signet", "GW", 1, true, false, false),
        ("Orzhov Signet", "WB", 1, true, false, false),
        ("Izzet Signet", "UR", 1, true, false, false),
        ("Golgari Signet", "BG", 1, true, false, false),
        ("Boros Signet", "RW", 1, true, false, false),
        ("Simic Signet", "GU", 1, true, false, false),
        ("Charcoal Diamond", "B", 0, false, true, false),
        ("Marble Diamond", "W", 0, false, true, false),
        ("Sky Diamond", "U", 0, false, true, false),
        ("Moss Diamond", "G", 0, false, true, false),
        ("Fire Diamond", "R", 0, false, true, false),
        ("Obelisk of Bant", "GWU", 0, false, false, false),
        ("Obelisk of Esper", "WUB", 0, false, false, false),
        ("Obelisk of Grixis", "UBR", 0, false, false, false),
        ("Obelisk of Jund", "BRG", 0, false, false, false),
        ("Obelisk of Naya", "RGW", 0, false, false, false),
        ("Darksteel Ingot", "WUBRG", 0, false, false, false),
        ("Lotus Petal", "WUBRG", 0, false, false, true),
        ("Mana Cylix", "WUBRG", 1, false, false, false),
        ("Chromatic Star", "WUBRG", 1, false, false, true),
        ("Kaleidostone", "WUBRG", 5, true, false, true),
        ("Decanter of Endless Water", "WUBRG", 0, false, false, false),
    ] {
        let mut base = scenario(P);
        let rock = play(&mut base, name, None);
        assert_eq!(base.object_view(rock).tapped, tapped, "{name}");
        assert_eq!(
            base.keywords(rock).contains(Keywords::INDESTRUCTIBLE),
            name == "Darksteel Ingot",
            "{name}"
        );
        if name == "Decanter of Endless Water" {
            assert_eq!(base.maximum_hand_size(P), None);
        }
        if tapped {
            base.state.objects[rock as usize].tapped = false;
        }
        base.state.players[0].mana = [0, 0, 0, 0, 0, price];
        let expected = if together {
            vec![pool(colors)]
        } else {
            colors
                .chars()
                .map(|c| pool(&c.to_string()))
                .collect::<Vec<_>>()
        };
        let outputs = base
            .legal_actions()
            .into_iter()
            .filter_map(|a| match a {
                Action::AnnounceMana {
                    card, production, ..
                }
                | Action::ActivateMana {
                    card, production, ..
                } if card == rock => Some(production),
                _ => None,
            })
            .collect::<Vec<_>>();
        // When a cost intervenes, a zero announcement can defer the color choice.
        assert!(
            outputs.iter().all(|p| *p == [0; 6] || expected.contains(p)),
            "{name}"
        );
        if outputs.contains(&[0; 6]) {
            let mut delayed = base.clone();
            let late = Action::AnnounceMana {
                card: rock,
                ability: 0,
                counter_payment: Counters::default(),
                production: [0; 6],
            };
            apply_raw_and_index(&mut delayed, late);
            if matches!(delayed.state.pending, Pending::PayCosts { .. }) {
                pay(&mut delayed);
            }
            let choices = delayed.legal_actions();
            assert!(
                expected
                    .iter()
                    .all(|&production| choices.contains(&Action::ChooseMana { production })),
                "{name}"
            );
            assert!(!choices.contains(&Action::ChooseMana { production: [0; 6] }));
        }
        for production in expected {
            let mut g = base.clone();
            produce(&mut g, rock, production);
            assert_eq!(g.state.players[0].mana, production, "{name}");
            assert_eq!(
                g.state.players[0].cards_drawn_this_turn,
                u64::from(matches!(name, "Chromatic Star" | "Kaleidostone")),
                "{name}"
            );
            if sacrifice {
                assert_eq!(g.object_view(rock).zone, Zone::Graveyard, "{name}");
            } else {
                assert!(g.object_view(rock).tapped, "{name}");
            }
        }
    }
}

#[test]
fn mana_artifacts_can_trade_their_tap_and_colors_for_cards() {
    for (name, colors, price) in [
        ("Azorius Cluestone", "WU", "WU"),
        ("Dimir Cluestone", "UB", "UB"),
        ("Rakdos Cluestone", "BR", "BR"),
        ("Gruul Cluestone", "RG", "RG"),
        ("Selesnya Cluestone", "GW", "GW"),
        ("Orzhov Cluestone", "WB", "WB"),
        ("Izzet Cluestone", "UR", "UR"),
        ("Golgari Cluestone", "BG", "BG"),
        ("Boros Cluestone", "RW", "RW"),
        ("Simic Cluestone", "GU", "GU"),
        ("Abzan Banner", "WBG", "WBG"),
        ("Jeskai Banner", "URW", "URW"),
        ("Mardu Banner", "RWB", "RWB"),
        ("Sultai Banner", "BGU", "BGU"),
        ("Temur Banner", "GUR", "GUR"),
        ("Mind Stone", "C", "C"),
        ("Infernal Idol", "B", "BBC"),
    ] {
        let mut g = scenario(P);
        let rock = play(&mut g, name, None);
        g.state.players[0].mana = [0; 6];
        for c in colors.chars() {
            let mut branch = g.clone();
            let production = pool(&c.to_string());
            produce(&mut branch, rock, production);
            assert_eq!(branch.state.players[0].mana, production, "{name}");
            assert!(branch.object_view(rock).tapped);
        }
        g.state.players[0].mana = pool(price);
        activate(&mut g, rock, 1, None);
        assert_eq!(g.object_view(rock).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.state.players[0].mana, [0; 6], "{name}");
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Infernal Idol" { 2 } else { 1 },
            "{name}"
        );
        assert_eq!(
            g.state.players[0].life,
            if name == "Infernal Idol" { 18 } else { 20 },
            "{name}"
        );
    }
}

fn can_generate_mana(g: &Game, source: CardId) -> bool {
    g.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,..}|Action::AnnounceMana{card,..} if *card==source))
}

pub(super) fn resolve_on(g: &mut Game, spell: &str, id: CardId) {
    let card = put(g, P, spell, Zone::Hand);
    cast(g, card, Some(Target::Card(id)));
    settle(g);
}

#[test]
fn attachment_restrictions_cover_attacking_blocking_and_mana_abilities() {
    for (name, power, toughness, attack, block, prohibit) in [
        ("Cast into Darkness", -2, 0, false, true, false),
        ("Crippling Blight", -1, -1, false, true, false),
        ("Cagemail", 2, 2, true, false, false),
        ("Forced Worship", 0, 0, true, false, false),
        ("Cage of Hands", 0, 0, true, true, false),
        ("Pious Interdiction", 0, 0, true, true, false),
        ("Arrest", 0, 0, true, true, true),
        ("Stasis Cocoon", 0, 0, true, true, true),
        ("Viper's Kiss", -1, -1, false, false, true),
        ("Copper Carapace", 2, 2, false, true, false),
        ("Sluggishness", 0, 0, false, true, false),
        ("Cessation", 0, 0, true, false, false),
        ("Undying Rage", 2, 2, false, true, false),
        ("Choking Restraints", 0, 0, true, true, false),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        assert!(can_generate_mana(&g, unit));
        let source = if name == "Copper Carapace" {
            let equipment = play(&mut g, name, None);
            activate(&mut g, equipment, 0, Some(Target::Card(unit)));
            equipment
        } else {
            play(&mut g, name, Some(Target::Card(unit)))
        };
        assert_eq!(stats(&g, unit), (2 + power, 2 + toughness), "{name}");
        assert_eq!(g.combat_restricted(unit, true), attack, "{name}");
        assert_eq!(g.combat_restricted(unit, false), block, "{name}");
        assert_eq!(can_generate_mana(&g, unit), !prohibit, "{name}");
        assert_eq!(
            g.state.players[0].life,
            if name == "Pious Interdiction" { 22 } else { 20 }
        );
        match name {
            "Cage of Hands" | "Forced Worship" => {
                activate(&mut g, source, 0, None);
                assert_eq!(g.object_view(source).zone, Zone::Hand);
            }
            "Choking Restraints" => {
                activate(&mut g, source, 0, None);
                assert_eq!(g.object_view(source).zone, Zone::Graveyard);
                assert_eq!(g.object_view(unit).zone, Zone::Exile);
                continue;
            }
            "Sluggishness" | "Cessation" | "Undying Rage" => {
                resolve_on(&mut g, "Disenchant", source);
                assert_eq!(g.object_view(source).zone, Zone::Hand, "{name}");
            }
            _ => {
                g.move_object(source, Zone::Exile);
            }
        }
        assert!(!g.combat_restricted(unit, true));
        assert!(!g.combat_restricted(unit, false));
        assert!(can_generate_mana(&g, unit));
    }
}

#[test]
fn unblockable_and_grounding_effects_change_legal_blocks() {
    for (name, ground, power) in [
        ("Cloak of Mists", false, 0),
        ("Tricks of the Trade", false, 2),
        ("Grounded", true, 0),
        ("Tightening Coils", true, -6),
    ] {
        let mut g = scenario(P);
        let attacker = put(
            &mut g,
            P,
            if ground { "Wind Drake" } else { "Bear Cub" },
            Zone::Battlefield,
        );
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        assert_eq!(g.can_block_pair(blocker, attacker), !ground);
        let aura = play(&mut g, name, Some(Target::Card(attacker)));
        assert_eq!(stats(&g, attacker), (2 + power, 2), "{name}");
        assert_eq!(g.can_block_pair(blocker, attacker), ground, "{name}");
        g.move_object(aura, Zone::Exile);
        assert_eq!(g.can_block_pair(blocker, attacker), !ground);
    }
}

pub(super) fn granted(g: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    let grantor = g.object_ref(source);
    act(g, Action::AnnounceAttachedAbility { grantor, ability });
    if let Some(t) = target {
        choose_targets(g, &[t]);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

#[test]
fn untap_restrictions_apply_only_during_the_controller_step() {
    for (name, flash, taps) in [
        ("Inertia Bubble", false, false),
        ("Ice Over", false, false),
        ("Coma Veil", false, false),
        ("Malfunction", false, true),
        ("Encrust", false, false),
        ("Bonds of Quicksilver", true, false),
        ("Paralyzing Grasp", false, false),
        ("Dehydration", false, false),
        ("Eternity Snare", false, false),
        ("Leaden Fists", true, false),
        ("Shackles", false, false),
        ("Frozen Solid", false, false),
        ("Singing Bell Strike", false, true),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(g.keywords(aura).contains(Keywords::FLASH), flash, "{name}");
        assert_eq!(g.object_view(unit).tapped, taps, "{name}");
        assert_eq!(
            stats(&g, unit),
            if name == "Leaden Fists" {
                (5, 5)
            } else {
                (2, 2)
            }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name == "Eternity Snare")
        );
        if name == "Encrust" {
            assert!(!can_generate_mana(&g, unit));
        }
        g.state.objects[unit as usize].tapped = true;
        let witness = put(&mut g, P, "Forest", Zone::Battlefield);
        g.state.objects[witness as usize].tapped = true;
        g.untap_active_player();
        assert!(g.object_view(unit).tapped, "{name}");
        assert!(!g.object_view(witness).tapped);
        match name {
            "Shackles" => {
                activate(&mut g, aura, 0, None);
                assert_eq!(g.object_view(aura).zone, Zone::Hand);
            }
            "Singing Bell Strike" => {
                granted(&mut g, aura, 0, None);
                assert!(!g.object_view(unit).tapped);
                continue;
            }
            "Frozen Solid" => {
                resolve_on(&mut g, "Giant Growth", unit);
                resolve_on(&mut g, "Shock", unit);
                assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
                continue;
            }
            _ => {
                g.move_object(aura, Zone::Exile);
            }
        }
        g.untap_active_player();
        assert!(!g.object_view(unit).tapped, "{name}");
    }
}

#[test]
fn auras_return_to_hand_by_activation_or_graveyard_trigger() {
    for (name, x, y, keyword, fire, paid) in [
        ("Rancor", 2, 0, Keywords::TRAMPLE, false, false),
        ("Brilliant Halo", 1, 2, Keywords::NONE, false, false),
        ("Despondency", -2, 0, Keywords::NONE, false, false),
        ("Launch", 0, 0, Keywords::FLYING, false, false),
        ("Conviction", 1, 3, Keywords::NONE, false, true),
        ("Mourning", -2, 0, Keywords::NONE, false, true),
        ("Viscerid Armor", 1, 1, Keywords::NONE, false, true),
        ("Whip Silk", 0, 0, Keywords::REACH, false, true),
        ("Shimmering Wings", 0, 0, Keywords::FLYING, false, true),
        ("Crown of Flames", 0, 0, Keywords::NONE, true, true),
        ("Ghitu Firebreathing", 0, 0, Keywords::NONE, true, true),
        ("Fiery Mantle", 0, 0, Keywords::NONE, true, false),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (3 + x, 3 + y), "{name}");
        assert_eq!(g.keywords(unit), keyword, "{name}");
        assert_eq!(
            g.keywords(aura).contains(Keywords::FLASH),
            name == "Ghitu Firebreathing"
        );
        if fire {
            activate(&mut g, aura, 0, None);
            assert_eq!(stats(&g, unit), (4, 3));
        }
        if paid {
            activate(&mut g, aura, u16::from(fire), None);
        } else {
            resolve_on(&mut g, "Disenchant", aura);
        }
        assert_eq!(g.object_view(aura).zone, Zone::Hand, "{name}");
        assert_eq!(
            stats(&g, unit),
            if fire { (4, 3) } else { (3, 3) },
            "{name}"
        );
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
}

#[test]
fn aura_pumps_expire_and_sacrifices_remove_the_static_bonus() {
    for (name, x, y, dx, dy) in [
        ("Armor of Faith", 1, 1, 0, 1),
        ("Holy Armor", 0, 2, 0, 1),
        ("Stonehands", 0, 2, 1, 0),
        ("Firebreathing", 0, 0, 1, 0),
        ("Flowstone Blade", 0, 0, 1, -1),
        ("Flowstone Embrace", 0, 0, 2, -2),
        ("Briar Shield", 1, 1, 3, 3),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (3 + x, 3 + y), "{name}");
        activate(&mut g, aura, 0, None);
        let (px, py) = if name == "Briar Shield" {
            (3, 3)
        } else {
            (3 + x, 3 + y)
        };
        assert_eq!(g.on_battlefield(aura), name != "Briar Shield");
        assert_eq!(g.object_view(aura).tapped, name == "Flowstone Embrace");
        assert_eq!(stats(&g, unit), (px + dx, py + dy), "{name}");
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (px, py), "{name}");
    }
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Accelerated Evolution", Some(Target::Card(unit)));
    assert!(g.keywords(aura).contains(Keywords::FLASH));
    assert!(g.keywords(unit).contains(Keywords::HEXPROOF));
    g.finish_cleanup();
    assert_eq!(stats(&g, unit), (4, 4));
    assert!(!g.keywords(unit).contains(Keywords::HEXPROOF));
}

#[test]
fn damage_and_death_triggers_follow_the_bearer_through_a_zone_change() {
    for name in [
        "Mire Blight",
        "Mortal Wound",
        "False Demise",
        "Unhallowed Pact",
        "Squee's Embrace",
        "Bequeathal",
        "Shade's Form",
        "Sylvok Lifestaff",
    ] {
        let mut g = scenario(P);
        let owner = if matches!(name, "Sylvok Lifestaff" | "Shade's Form") {
            P
        } else {
            Q
        };
        let unit = put(&mut g, owner, "Hill Giant", Zone::Battlefield);
        let attachment = if name == "Sylvok Lifestaff" {
            let source = play(&mut g, name, None);
            activate(&mut g, source, 0, Some(Target::Card(unit)));
            assert_eq!(stats(&g, unit), (4, 3));
            source
        } else {
            play(&mut g, name, Some(Target::Card(unit)))
        };
        if name == "Squee's Embrace" {
            assert_eq!(stats(&g, unit), (5, 5));
        }
        if name == "Shade's Form" {
            granted(&mut g, attachment, 0, None);
            assert_eq!(stats(&g, unit), (4, 4));
        }
        let previous = g.object_ref(unit);
        resolve_on(
            &mut g,
            if matches!(name, "Mire Blight" | "Mortal Wound") {
                "Shock"
            } else {
                "Murder"
            },
            unit,
        );
        assert_ne!(g.object_ref(unit), previous);
        assert_eq!(g.on_battlefield(attachment), name == "Sylvok Lifestaff");
        match name {
            "False Demise" | "Unhallowed Pact" | "Shade's Form" => {
                assert_eq!(g.object_view(unit).controller, P, "{name}");
                assert!(g.on_battlefield(unit));
                assert_eq!(stats(&g, unit), (3, 3));
            }
            "Squee's Embrace" => assert_eq!(g.object_view(unit).zone, Zone::Hand),
            _ => assert_eq!(g.object_view(unit).zone, Zone::Graveyard, "{name}"),
        }
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Bequeathal" { 2 } else { 0 }
        );
        assert_eq!(
            g.state.players[0].life,
            if name == "Sylvok Lifestaff" { 23 } else { 20 }
        );
    }
}

#[test]
fn zendikons_retain_land_abilities_and_recover_the_dying_land() {
    for (name, x, y, color, subtype, keyword) in [
        ("Corrupted Zendikon", 3, 3, 4, "Ooze", Keywords::NONE),
        ("Crusher Zendikon", 4, 2, 8, "Beast", Keywords::TRAMPLE),
        ("Guardian Zendikon", 2, 6, 1, "Wall", Keywords::DEFENDER),
        ("Vastwood Zendikon", 6, 4, 16, "Elemental", Keywords::NONE),
        ("Wind Zendikon", 2, 2, 2, "Elemental", Keywords::FLYING),
    ] {
        let mut g = scenario(P);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(land)));
        assert_eq!(stats(&g, land), (x, y), "{name}");
        assert_eq!(g.object_view(land).kinds & 3, 3);
        assert_eq!(g.object_view(land).colors, color);
        assert!(g.has_subtype(land, subtype) && g.has_subtype(land, "Forest"));
        assert_eq!(g.keywords(land), keyword);
        let previous = g.state.players[0].mana[4];
        apply_raw_and_index(&mut g, Action::TapMana { card: land });
        assert_eq!(g.state.players[0].mana[4], previous + 1);
        resolve_on(&mut g, "Murder", land);
        assert_eq!(g.object_view(land).zone, Zone::Hand, "{name}");
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert!(!g.is_creature(land));
    }
}

#[test]
fn shape_changing_auras_preserve_colors_and_clear_only_specific_characteristics() {
    for (name, x, y, subtype, remove) in [
        ("Illusory Wrappings", 0, 2, "Dragon", false),
        ("Reduce in Stature", 0, 2, "Dragon", false),
        ("Lignify", 0, 4, "Treefolk", true),
        ("Reprobation", 0, 1, "Coward", true),
        ("Utter Insignificance", 1, 1, "Dragon", true),
        ("Fog on the Barrow-Downs", 5, 5, "Spirit", false),
    ] {
        let mut g = scenario(P);
        let dragon = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(dragon)));
        assert_eq!(stats(&g, dragon), (x, y), "{name}");
        assert_eq!(g.object_view(dragon).colors, 8, "{name}");
        assert!(g.has_subtype(dragon, subtype), "{name}");
        assert_eq!(g.has_subtype(dragon, "Dragon"), subtype == "Dragon");
        assert_eq!(
            g.keywords(dragon).contains(Keywords::FLYING),
            !remove,
            "{name}"
        );
        assert_eq!(g.combat_restricted(dragon, true), subtype == "Spirit");
        assert_eq!(g.combat_restricted(dragon, false), subtype == "Spirit");
        if name == "Utter Insignificance" {
            assert!(g.keywords(aura).contains(Keywords::FLASH));
            activate(&mut g, aura, 0, None);
            assert_eq!(g.object_view(dragon).zone, Zone::Exile);
        } else {
            g.move_object(aura, Zone::Exile);
            assert!(g.has_subtype(dragon, "Dragon"));
            assert_eq!(stats(&g, dragon), (5, 5));
        }
    }
}

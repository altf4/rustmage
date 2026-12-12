use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn identity(slug: &str) -> Card {
    Card::from_name(&format!("@token/neo-{slug}")).unwrap()
}

fn make(g: &mut Game, player: Player, slug: &str) -> CardId {
    g.create_token_batch_capture(player, identity(slug), 1, false, None, true)[0].card
}

#[test]
fn factories_supply_the_exact_creature_types_colors_stats_and_abilities() {
    let titan = Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::HASTE);
    for (slug, expected, colors, subtypes, keyword, artifact, legendary) in [
        (
            "pilot",
            (1, 1),
            0,
            &["Pilot"][..],
            Keywords::CREW_VEHICLES_PLUS_TWO,
            false,
            false,
        ),
        (
            "colorless-spirit",
            (1, 1),
            0,
            &["Spirit"],
            Keywords::NONE,
            false,
            false,
        ),
        (
            "samurai",
            (2, 2),
            1,
            &["Samurai"],
            Keywords::VIGILANCE,
            false,
            false,
        ),
        (
            "ninja",
            (1, 1),
            2,
            &["Ninja"],
            Keywords::CANT_BE_BLOCKED,
            false,
            false,
        ),
        (
            "rat-rogue",
            (1, 1),
            4,
            &["Rat", "Rogue"],
            Keywords::NONE,
            false,
            false,
        ),
        (
            "red-construct",
            (3, 1),
            8,
            &["Construct"],
            Keywords::HASTE,
            true,
            false,
        ),
        (
            "dragon-spirit",
            (5, 5),
            8,
            &["Dragon", "Spirit"],
            Keywords::FLYING,
            false,
            false,
        ),
        (
            "goblin-shaman",
            (2, 2),
            8,
            &["Goblin", "Shaman"],
            Keywords::NONE,
            false,
            false,
        ),
        (
            "red-spirit",
            (2, 2),
            8,
            &["Spirit"],
            Keywords::MENACE,
            false,
            false,
        ),
        (
            "human-monk",
            (1, 1),
            16,
            &["Human", "Monk"],
            Keywords::NONE,
            false,
            false,
        ),
        (
            "green-spirit",
            (4, 5),
            16,
            &["Spirit"],
            Keywords::NONE,
            false,
            false,
        ),
        (
            "keimi",
            (3, 3),
            4 | 16,
            &["Frog"],
            Keywords::NONE,
            false,
            true,
        ),
        ("mechtitan", (10, 10), 31, &["Construct"], titan, true, true),
        (
            "construct",
            (1, 1),
            0,
            &["Construct"],
            Keywords::NONE,
            true,
            false,
        ),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let id = make(&mut g, p, slug);
        let view = g.object_view(id);
        assert!(view.is_token() && view.is_creature() && !view.tapped);
        assert_eq!(view.colors, colors, "{slug}");
        assert_eq!(stats(&g, id), expected, "{slug}");
        assert_eq!(view.kinds & 16 != 0, artifact, "{slug}");
        assert_eq!(view.card.is_legendary(), legendary, "{slug}");
        for ty in subtypes {
            assert!(view.has_subtype(ty), "{slug}, {ty}");
        }
        assert_eq!(g.keywords(id), keyword, "{slug}");
        if slug == "pilot" {
            let vehicle = put(&mut g, p, "Broadcast Rambler", Zone::Battlefield);
            let mount = put(&mut g, p, "Unswerving Sloth", Zone::Battlefield);
            assert_eq!(g.crew_saddle_power(id, vehicle, "Vehicle"), 3);
            assert_eq!(g.crew_saddle_power(id, mount, "Mount"), 1);
        }
    }
    assert_eq!(
        identity("green-x-spirit").token_info().unwrap().subtypes,
        "Spirit"
    );
}

#[test]
fn the_monk_taps_for_green_and_the_notebook_discounts_spells_and_draws() {
    let p = Player::P1;
    let mut g = scenario(p);
    let monk = make(&mut g, p, "human-monk");
    let ability = Action::ActivateMana {
        card: monk,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
    };
    reject(&mut g, ability.clone());
    g.state.objects[monk as usize].summoning_sick = false;
    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, ability);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
    let notebook = make(&mut g, p, "tamiyos-notebook");
    let view = g.object_view(notebook);
    assert!(view.card.is_legendary() && view.has_subtype("Book"));
    assert_eq!(view.colors, 0);
    assert_eq!(view.name(), "Tamiyo's Notebook");
    let giant = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    cast(&mut g, giant, None);
    settle(&mut g);
    assert!(g.on_battlefield(giant));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let count = g.hand_count(p);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: notebook,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(notebook).tapped);
    assert_eq!(g.hand_count(p), count + 1);
}

#[test]
fn the_shaman_attacks_for_treasure_and_keimi_drains_on_its_controllers_enchantment_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let shaman = make(&mut g, p, "goblin-shaman");
    g.state.objects[shaman as usize].summoning_sick = false;
    make(&mut g, p, "keimi");
    let aura = put(&mut g, p, "Pacifism", Zone::Hand);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, aura, Some(Target::Card(target)));
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [21, 19]);
    g.begin_step(Step::BeginCombat);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Attack { card: shaman });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert_eq!(
        g.state
            .objects
            .iter()
            .filter(|o| o.controller == p
                && o.zone == Zone::Battlefield
                && o.card == Card::from_catalogue_id(5302))
            .count(),
        1
    );
}

#[test]
fn the_emblems_trigger_for_their_controllers_creatures_and_artifacts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let kaito = Card::from_name("@emblem/neo-kaito").unwrap();
    let tezz = Card::from_name("@emblem/neo-tezzeret").unwrap();
    g.create_emblem(p, kaito);
    g.create_emblem(p, tezz);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rock = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    g.tap_objects_as(p, &[attacker, rock, foreign]);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let count = g.hand_count(p);
    settle(&mut g);
    assert_eq!(g.hand_count(p), count + 1);
    let good = put(&mut g, p, "Walking Corpse", Zone::Library);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Library);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(attacker),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    g.give_priority();
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: good });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.on_battlefield(good));
    assert!(!g.object_view(good).tapped);
}

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn make(g: &mut Game, player: Player, name: &str) -> CardId {
    let token = Card::from_name(name).unwrap();
    g.create_token_batch_capture(player, token, 1, false, None, true)[0].card
}

#[test]
fn printed_token_recipes_have_their_own_colors_types_stats_and_abilities() {
    let p = Player::P1;
    for (name, power, toughness, colors, subtypes, keywords, abilities) in [
        (
            "@token/4358ca2f014ed2976091b033",
            1,
            1,
            1,
            &["Human"][..],
            Keywords::NONE,
            false,
        ),
        (
            "@token/spirit_1_1_white_flying",
            1,
            1,
            1,
            &["Spirit"],
            Keywords::FLYING,
            true,
        ),
        (
            "@token/vow-dorothea-spirit",
            4,
            4,
            1,
            &["Spirit"],
            Keywords::FLYING,
            true,
        ),
        (
            "@token/vow-spirit-cleric",
            1,
            1,
            1,
            &["Spirit", "Cleric"],
            Keywords::NONE,
            true,
        ),
        ("@token/vow-slug", 1, 1, 4, &["Slug"], Keywords::NONE, false),
        (
            "@token/vow-sorin-vampire",
            2,
            3,
            4,
            &["Vampire"],
            Keywords::FLYING.union(Keywords::LIFELINK),
            true,
        ),
        (
            "@token/47a984d1dc0d0363f137a7dd",
            2,
            2,
            4,
            &["Zombie"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/vow-red-human",
            1,
            1,
            8,
            &["Human"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/vow-red-wolf",
            3,
            2,
            8,
            &["Wolf"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/vow-boar",
            3,
            1,
            16,
            &["Boar"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/3512fba4bfa3f3fcf0f1eb9a",
            1,
            1,
            16,
            &["Insect"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/hob-wolf",
            2,
            2,
            16,
            &["Wolf"],
            Keywords::NONE,
            false,
        ),
        (
            "@token/vow-training-human-soldier",
            1,
            1,
            17,
            &["Human", "Soldier"],
            Keywords::NONE,
            true,
        ),
        (
            "@token/vow-coffin-vampire",
            1,
            1,
            5,
            &["Vampire"],
            Keywords::LIFELINK,
            true,
        ),
    ] {
        let mut g = scenario(p);
        let id = make(&mut g, p, name);
        let token = g.object_view(id);
        assert!(token.is_token() && token.is_creature() && token.zone == Zone::Battlefield);
        assert_eq!(
            (token.power, token.toughness, token.colors),
            (power, toughness, colors),
            "{name}"
        );
        assert!(subtypes.iter().all(|s| token.has_subtype(s)), "{name}");
        assert_eq!(token.keywords, keywords, "{name}");
        assert_eq!(g.object_has_rules_abilities(id), abilities, "{name}");
        assert_eq!(
            g.object_search_filter_matches(SearchFilter::NoAbilities, id),
            !abilities,
            "{name}"
        );
    }
}

#[test]
fn sampled_tokens_keep_their_size_while_the_spirit_cleric_tracks_all_its_controllers_spirits() {
    let p = Player::P0;
    let mut g = scenario(p);
    let cleric = make(&mut g, p, "@token/vow-spirit-cleric");
    let ally = make(&mut g, p, "@token/spirit_1_1_white_flying");
    make(&mut g, p.other(), "@token/vow-dorothea-spirit");
    assert_eq!(stats(&g, cleric), (2, 2));
    for (name, size, colors, subtype, keywords, ability) in [
        (
            "@token/vow-stitched-zombie",
            6,
            2,
            "Zombie",
            Keywords::NONE,
            false,
        ),
        (
            "@token/vow-dragon-illusion",
            4,
            8,
            "Dragon",
            Keywords::FLYING.union(Keywords::HASTE),
            true,
        ),
    ] {
        let card = Card::from_name(name).unwrap();
        g.create_sized_token(p, card, size);
        g.advance_replacements(false);
        let id = g
            .state
            .objects
            .iter()
            .position(|o| o.card == card && o.zone == Zone::Battlefield)
            .unwrap() as CardId;
        let view = g.object_view(id);
        assert!(view.is_token() && view.has_subtype(subtype));
        if subtype == "Dragon" {
            assert!(view.has_subtype("Illusion"));
        }
        assert_eq!(
            (view.power, view.toughness, view.colors, view.keywords),
            (size as i128, size as i128, colors, keywords)
        );
        assert_eq!(g.object_has_rules_abilities(id), ability);
        assert_eq!(
            g.object_search_filter_matches(SearchFilter::NoAbilities, id),
            !ability
        );
    }
    g.move_object(ally, Zone::Exile);
    assert_eq!(stats(&g, cleric), (1, 1));
}

#[test]
fn the_soldier_trains_and_the_emblem_counts_mana_including_kicker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let soldier = make(&mut g, p, "@token/vow-training-human-soldier");
    g.state.objects[soldier as usize].summoning_sick = false;
    let veteran = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [soldier, veteran] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert_eq!(g.counter_count(soldier, CounterKind::PlusOne), 1);

    let mut g = scenario(p);
    g.create_emblem(
        p,
        Card::from_name("@emblem/vow-chandra-dressed-to-kill").unwrap(),
    );
    let blue = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, blue, None);
    settle(&mut g);
    for (kicked, expected) in [(false, 3), (true, 9)] {
        let mut child = g.clone();
        let spell = put(&mut child, p, "Burst Lightning", Zone::Hand);
        act(&mut child, Action::AnnounceCast { card: spell });
        act(&mut child, Action::ChooseKicker { pay: kicked });
        let target = Action::ChooseTarget {
            target: Target::Player(p.other()),
        };
        act(&mut child, target.clone());
        if child.legal_actions().contains(&Action::FinishTargets) {
            act(&mut child, Action::FinishTargets);
        }
        pay(&mut child);
        act(&mut child, target);
        if child.legal_actions().contains(&Action::FinishTargets) {
            act(&mut child, Action::FinishTargets);
        }
        settle(&mut child);
        assert_eq!(child.state.players[p.other().index()].life, 20 - expected);
    }
}

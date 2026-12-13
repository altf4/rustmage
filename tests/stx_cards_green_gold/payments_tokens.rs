use super::*;
use crate::support::{put, reject, scenario};

#[test]
fn every_registered_identity_round_trips_through_the_deck_and_keeps_the_opening_hand_private() {
    for id in 8885..=8952 {
        let card = Card::from_catalogue_id(id);
        assert_eq!(Card::from_name(card.identity()), Some(card));
        let owner = if id % 2 == 0 { Player::P0 } else { Player::P1 };
        let mut decks = [vec![Card::Forest; 7], vec![Card::Forest; 7]];
        decks[owner.index()] = vec![card; 7];
        let mut g = Game::new(Config {
            decks,
            starting_player: owner,
            seed: 3201,
            deck_rules: DeckRules::Freeform,
        })
        .unwrap();
        let mine = g.observe(owner);
        assert_eq!(
            mine.objects
                .iter()
                .filter(|o| o.zone == Zone::Hand && o.card == card && o.owner == owner)
                .count(),
            7,
            "{card:?}"
        );
        assert!(
            !g.observe(owner.other())
                .objects
                .iter()
                .any(|o| o.zone == Zone::Hand && o.owner == owner),
            "{card:?}"
        );
        checked(&mut g, Action::Keep);
    }
}

#[test]
fn hybrid_casts_accept_each_exact_color_split_and_reject_colorless_substitutions() {
    // The pair is the pair of hybrid colors. Fixed colored pips and generic mana are independent.
    for (name, first, second, symbols, fixed_first, fixed_second, generic, x, targeted) in [
        ("Dramatic Finale", 0, 2, 4, 0, 0, 0, None, false),
        ("Elemental Expressionist", 1, 3, 4, 0, 0, 0, None, false),
        ("Elemental Summoning", 1, 3, 2, 0, 0, 3, None, false),
        ("Fractal Summoning", 4, 1, 2, 0, 0, 0, Some(2), false),
        ("Inkling Summoning", 0, 2, 2, 0, 0, 1, None, false),
        ("Lorehold Pledgemage", 3, 0, 2, 0, 0, 1, None, false),
        ("Maelstrom Muse", 1, 3, 1, 1, 1, 1, None, false),
        ("Make Your Mark", 3, 0, 1, 0, 0, 0, None, true),
        ("Manifestation Sage", 4, 1, 4, 0, 0, 0, None, false),
        ("Pest Summoning", 2, 4, 2, 0, 0, 1, None, false),
        ("Prismari Pledgemage", 1, 3, 2, 0, 0, 0, None, false),
        ("Quandrix Cultivator", 4, 1, 1, 1, 1, 1, None, false),
        ("Quandrix Pledgemage", 4, 1, 2, 0, 0, 1, None, false),
        ("Returned Pastcaller", 3, 0, 1, 1, 1, 3, None, false),
        ("Rise of Extus", 0, 2, 2, 0, 0, 4, None, true),
        ("Shadewing Laureate", 0, 2, 1, 1, 1, 0, None, false),
        ("Silverquill Pledgemage", 0, 2, 2, 0, 0, 1, None, false),
        ("Spirit Summoning", 3, 0, 2, 0, 0, 1, None, false),
        ("Square Up", 4, 1, 1, 0, 0, 1, None, true),
    ] {
        let p = Player::P1;
        let mut root = scenario(p);
        let spell = put(&mut root, p, name, Zone::Hand);
        let target = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
        let targets = targeted
            .then_some(Target::Card(target))
            .into_iter()
            .collect::<Vec<_>>();
        root.state.players[p.index()].mana = [
            0,
            0,
            0,
            0,
            0,
            generic + symbols + fixed_first + fixed_second + x.unwrap_or(0),
        ];
        reject(&mut root, Action::AnnounceCast { card: spell });
        for share in 0..=symbols {
            let mut g = root.clone();
            let mut pool = [0; 6];
            pool[first] = fixed_first + share;
            pool[second] = fixed_second + symbols - share;
            pool[5] = generic + x.unwrap_or(0);
            g.state.players[p.index()].mana = pool;
            assert!(
                g.legal_actions()
                    .contains(&Action::AnnounceCast { card: spell }),
                "{name} {pool:?}"
            );
            begin_cast(&mut g, spell, None, x, &targets);
            assert_eq!(g.object_view(spell).zone, Zone::Stack, "{name} {pool:?}");
            assert_eq!(
                g.observe(p).players[p.index()].mana,
                [0; 6],
                "{name} {pool:?}"
            );
        }
    }
}

#[test]
fn summoning_spells_create_the_registered_factories_under_the_casters_control() {
    for (name, token, count, expected, types, colors, keywords) in [
        (
            "Elemental Masterpiece",
            8983,
            2,
            (4, 4),
            "Elemental",
            10,
            Keywords::NONE,
        ),
        (
            "Elemental Summoning",
            8983,
            1,
            (4, 4),
            "Elemental",
            10,
            Keywords::NONE,
        ),
        (
            "Inkling Summoning",
            8984,
            1,
            (2, 1),
            "Inkling",
            5,
            Keywords::FLYING,
        ),
        (
            "Pest Summoning",
            8985,
            2,
            (1, 1),
            "Pest",
            20,
            Keywords::NONE,
        ),
        (
            "Spirit Summoning",
            5472,
            1,
            (3, 2),
            "Spirit",
            9,
            Keywords::NONE,
        ),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        begin_cast(&mut g, spell, None, None, &[]);
        finish(&mut g);
        let produced = factory(&g, p, token);
        assert_eq!(produced.len(), count, "{name}");
        assert!(factory(&g, p.other(), token).is_empty());
        for o in produced {
            assert_eq!((o.power, o.toughness), expected, "{name}");
            assert_eq!(o.colors, colors);
            assert!(g.has_subtype(o.id, types));
            assert!(o.keywords.contains(keywords));
            assert_eq!(o.owner, p);
        }
        if name == "Pest Summoning" {
            let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
            begin_cast(&mut g, wrath, None, None, &[]);
            finish(&mut g);
            assert_eq!(g.state.players[p.index()].life, 22);
            assert_eq!(g.state.players[p.other().index()].life, 20);
        }
    }
}

#[test]
fn a_hand_activation_discards_its_source_and_uses_either_color_for_the_exact_cost() {
    let p = Player::P0;
    for blue in 0..=2 {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Elemental Masterpiece", Zone::Hand);
        let ability = Action::AnnounceActivate {
            card: spell,
            ability: 0,
            counter_payment: Counters::default(),
        };
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut g, ability.clone());
        g.state.players[p.index()].mana = [0, blue, 0, 2 - blue, 0, 0];
        act(&mut g, ability);
        if matches!(g.state.pending, Pending::ActivationCost { .. }) {
            choose(&mut g, |a| matches!(a, Action::ChooseActivationCost { .. }));
        }
        pay(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(g.observe(p).players[p.index()].cards_discarded_this_turn, 1);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(factory(&g, p, 5302).is_empty());
        finish(&mut g);
        assert_eq!(factory(&g, p, 5302).len(), 1);
        assert!(factory(&g, p, 8983).is_empty());
    }
}

#[test]
fn a_zero_sized_token_enters_before_state_actions_and_the_entry_trigger_samples_the_current_hand() {
    let p = Player::P0;
    for x in [0, 3] {
        let mut g = scenario(p);
        put(&mut g, p, "Impact Tremors", Zone::Battlefield);
        let spell = put(&mut g, p, "Fractal Summoning", Zone::Hand);
        begin_cast(&mut g, spell, None, Some(x), &[]);
        finish(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 19);
        let tokens = factory(&g, p, 5347);
        if x == 0 {
            assert!(tokens.is_empty());
        } else {
            assert_eq!(tokens.len(), 1);
            assert_eq!(
                (
                    tokens[0].power,
                    tokens[0].toughness,
                    tokens[0].counters.plus_one
                ),
                (3, 3, 3)
            );
        }
    }
    let mut g = scenario(p);
    let sage = put(&mut g, p, "Manifestation Sage", Zone::Hand);
    put(&mut g, p, "Shock", Zone::Hand);
    let draw = put(&mut g, p, "Quick Study", Zone::Hand);
    begin_cast(&mut g, sage, None, None, &[]);
    resolve_top(&mut g);
    assert!(g.on_battlefield(sage));
    assert_eq!(g.hand_count(p), 2);
    let mut unmodified = g.clone();
    finish(&mut unmodified);
    assert_eq!(factory(&unmodified, p, 5347)[0].counters.plus_one, 2);
    begin_cast(&mut g, draw, None, None, &[]);
    finish(&mut g);
    assert_eq!(g.hand_count(p), 3);
    let token = &factory(&g, p, 5347)[0];
    assert_eq!(
        (token.power, token.toughness, token.counters.plus_one),
        (3, 3, 3)
    );
}

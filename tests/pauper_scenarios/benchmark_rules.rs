//! Library, stack targeting, combat and sacrifice interactions in the benchmark decks.
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, cast_x, choose_targets, resolve, tokens,
};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn balustrade_spy() {
    for player in [P, Q] {
        let mut g = scenario(P);
        let bottom = put(&mut g, player, "Island", Zone::Library);
        let land = put(&mut g, player, "Forest", Zone::Library);
        let top = put(&mut g, player, "Shock", Zone::Library);
        let card = put(&mut g, P, "Balustrade Spy", Zone::Hand);
        cast(&mut g, card, None);
        triggered(&mut g, &[Target::Player(player)]);
        assert!(g.keywords(card).contains(Keywords::FLYING));
        assert_eq!(stats(&g, card), (2, 3));
        for viewer in [P, Q] {
            let view = g.observe(viewer);
            assert_eq!(
                view.zone_reveals
                    .iter()
                    .map(|v| (v.card, v.owner, v.from))
                    .collect::<Vec<_>>(),
                [top, land].map(|id| (g.object_view(id).card, player, Zone::Library))
            );
        }
        assert_eq!(g.object_view(bottom).zone, Zone::Library);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    }
}

#[test]
fn tinder_wall() {
    let mut g = scenario(Q);
    let blocker = put(&mut g, P, "Tinder Wall", Zone::Battlefield);
    assert!(g.keywords(blocker).contains(Keywords::DEFENDER));
    assert_eq!(stats(&g, blocker), (0, 3));
    let attacker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [attacker, other] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    let mut mana = g.clone();
    apply_raw_and_index(
        &mut mana,
        Action::ActivateMana {
            card: blocker,
            ability: 0,
            payment: [0; 6],
            production: [0, 0, 0, 2, 0, 0],
            counter_payment: Counters::default(),
        },
    );
    assert!(mana.state.stack.is_empty());
    assert_eq!(mana.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(mana.state.players[0].mana, [0, 0, 0, 3, 0, 0]);
    announce_activation(&mut g, blocker, 1);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    apply_raw_and_index(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    choose_targets(&mut g, &[]);
    pay(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    let mut bounced = g.clone();
    let unsummon = put(&mut bounced, Q, "Unsummon", Zone::Hand);
    bounced.state.players[1].mana = [0, 1, 0, 0, 0, 0];
    if bounced.actor() != Some(Q) {
        act(&mut bounced, Action::Pass);
    }
    cast(&mut bounced, unsummon, Some(Target::Card(attacker)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(attacker).zone, Zone::Hand);
    assert_eq!(bounced.object_view(other).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn one_subtype_count_serves_the_entire_stack_target_menu() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(
                TargetRule::SpellManaValueAtMostControlledSubtype("Rat"),
            )),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Counterspell").unwrap(), &RULES)]);
    for width in [4, 48] {
        let mut g = scenario(Q);
        let counter = put(&mut g, P, "Counterspell", Zone::Hand);
        let mut stack = Vec::new();
        for _ in 0..width {
            let spell = put(&mut g, Q, "Shock", Zone::Hand);
            g.state.players[1].mana[3] = 1;
            cast(&mut g, spell, Some(Target::Player(P)));
            stack.push(spell);
        }
        for _ in 0..2 * width {
            put(&mut g, Q, "Ravenous Rats", Zone::Battlefield);
        }
        act(&mut g, Action::Pass);
        reject(&mut g, Action::AnnounceCast { card: counter });
        put(&mut g, P, "Ravenous Rats", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: counter });
        Game::take_controlled_rat_count_rows();
        let menu = g.legal_actions();
        let rows = Game::take_controlled_rat_count_rows();
        assert_eq!(rows, g.state.objects.len(), "{width} spells");
        for card in stack {
            assert!(menu.contains(&Action::ChooseTarget {
                target: Target::Spell(card)
            }));
        }
    }
}

#[test]
fn winding_way() {
    const LAND: CardTypeChoice = CardTypeChoice::Noncreature(NoncreatureCardType::Land);
    let mut g = scenario(P);
    let below = put(&mut g, P, "Island", Zone::Library);
    let group =
        ["Grizzly Bears", "Forest", "Shock", "Bear Cub"].map(|n| put(&mut g, P, n, Zone::Library));
    let spell = put(&mut g, P, "Winding Way", Zone::Hand);
    cast(&mut g, spell, None);
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCardType { .. })
    });
    for player in [P, Q] {
        assert!(g.observe(player).zone_reveals.is_empty());
    }
    assert_eq!(
        g.legal_actions(),
        [
            Action::Concede,
            Action::ChooseResolutionCardType {
                card_type: CardTypeChoice::Creature
            },
            Action::ChooseResolutionCardType { card_type: LAND },
        ]
    );
    reject(
        &mut g,
        Action::ChooseResolutionCardType {
            card_type: CardTypeChoice::Noncreature(NoncreatureCardType::Instant),
        },
    );
    for card_type in [LAND, CardTypeChoice::Creature] {
        let mut b = g.clone();
        apply_raw_and_index(&mut b, Action::ChooseResolutionCardType { card_type });
        settle(&mut b);
        for player in [P, Q] {
            assert_eq!(
                b.observe(player)
                    .zone_reveals
                    .iter()
                    .map(|row| row.card)
                    .collect::<Vec<_>>(),
                group
                    .iter()
                    .rev()
                    .map(|&id| b.object_view(id).card)
                    .collect::<Vec<_>>()
            );
        }
        for (i, id) in group.into_iter().enumerate() {
            let picked = if card_type == LAND {
                i == 1
            } else {
                i == 0 || i == 3
            };
            assert_eq!(b.observe(Q).known_hand.contains(&b.object_ref(id)), picked);
            assert_eq!(
                b.object_view(id).zone,
                if picked { Zone::Hand } else { Zone::Graveyard }
            );
        }
        assert_eq!(b.object_view(below).zone, Zone::Library);
    }
}

#[test]
fn balustrade_spy_reveals_the_whole_landless_library_even_when_empty() {
    for length in [0, 7] {
        let mut g = scenario(P);
        let library = g.state.players[0].library.clone();
        for &id in library.iter() {
            g.move_object(id, Zone::Exile);
        }
        let cards = (0..length)
            .map(|_| put(&mut g, P, "Shock", Zone::Library))
            .collect::<Vec<_>>();
        let spy = put(&mut g, P, "Balustrade Spy", Zone::Hand);
        cast(&mut g, spy, None);
        triggered(&mut g, &[Target::Player(P)]);
        assert!(g.state.players[0].library.is_empty());
        assert_eq!(g.observe(Q).zone_reveals.len(), length);
        assert!(
            cards
                .iter()
                .all(|&id| g.object_view(id).zone == Zone::Graveyard)
        );
        assert!(g.outcome().is_none());
    }
}

#[test]
fn spellstutter_sprite() {
    for extra in [None, Some("Universal Automaton"), Some("Faerie Seer")] {
        let mut g = scenario(Q);
        put(&mut g, Q, "Faerie Seer", Zone::Battlefield);
        if let Some(name) = extra {
            put(&mut g, P, name, Zone::Battlefield);
        }
        let spell = put(&mut g, Q, "Ivy Elemental", Zone::Hand);
        let sprite = put(&mut g, P, "Spellstutter Sprite", Zone::Hand);
        let bolt = put(&mut g, Q, "Lightning Bolt", Zone::Hand);
        // X=1 makes the spell cost two. Only our Faeries count.
        cast_x(&mut g, spell, 1, &[]);
        act(&mut g, Action::Pass);
        cast(&mut g, sprite, None);
        if extra.is_none() {
            resolve(&mut g);
            assert!(g.on_battlefield(spell));
            continue;
        }
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        assert_eq!(stats(&g, sprite), (1, 1));
        assert!(
            g.keywords(sprite)
                .contains(Keywords::FLYING.union(Keywords::FLASH))
        );
        apply_raw_and_index(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );
        choose_targets(&mut g, &[]);
        let mut removed = g.clone();
        cast(&mut removed, bolt, Some(Target::Card(sprite)));
        resolve(&mut removed);
        assert_eq!(removed.object_view(sprite).zone, Zone::Graveyard);
        assert!(removed.on_battlefield(spell));
        resolve(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    }
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Llanowar Elves", Zone::Hand);
    let sprite = put(&mut g, P, "Spellstutter Sprite", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    cast(&mut g, sprite, None);
    triggered(&mut g, &[Target::Spell(spell)]);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn writhing_chrysalis() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Writhing Chrysalis", Zone::Hand);
    let counter = put(&mut g, Q, "Counterspell", Zone::Hand);
    assert_eq!(g.object_view(card).card.colors(), 0);
    g.state.players[0].mana = [0, 0, 0, 1, 1, 2];
    cast(&mut g, card, None);
    let mut countered = g.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, counter, Some(Target::Spell(card)));
    resolve(&mut countered);
    let token = Card::from_catalogue_id(13274);
    assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
    assert_eq!(tokens(&countered, P, token).len(), 2);

    pass_pair(&mut g);
    let spawned = tokens(&g, P, token);
    assert_eq!(spawned.len(), 2);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    for (index, &id) in spawned.iter().enumerate() {
        assert_eq!(stats(&g, id), (0, 1));
        apply_raw_and_index(
            &mut g,
            Action::ActivateMana {
                card: id,
                ability: 0,
                payment: [0; 6],
                production: [0, 0, 0, 0, 0, 1],
                counter_payment: Counters::default(),
            },
        );
        resolve(&mut g);
        let body = g.object_view(card);
        assert!(body.keywords.contains(Keywords::REACH));
        assert_eq!(body.colors, 0);
        assert_eq!(body.counters.plus_one, index as u64);
        assert_eq!(stats(&g, card), (2 + index as i128, 3 + index as i128));
    }
    let wall = put(&mut g, P, "Tinder Wall", Zone::Battlefield);
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana{card,..} if *card==wall),
    );
    resolve(&mut g);
    assert_eq!(g.object_view(card).counters.plus_one, 1);
}

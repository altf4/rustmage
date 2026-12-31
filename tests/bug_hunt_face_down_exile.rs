use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        Card, CastRelation, CountFilter, CounterKind, Effect, EntryProcessorSpec, Instruction,
        StatValue, TargetPlan,
        authored::{CardExtras, CardRules},
        fixture_rules,
    },
    engine::*,
};

#[test]
fn huskburster_swarm_ignores_creature_types_of_face_down_exiled_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let cage = put(&mut g, p, "Collector's Cage", Zone::Hand);
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    let swarm = put(&mut g, p, "Huskburster Swarm", Zone::Hand);
    cast(&mut g, cage, None);
    for _ in 0..12 {
        if matches!(g.state.pending, Pending::EffectLibrarySelection { .. }) {
            break;
        }
        choose(&mut g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    act(&mut g, Action::SelectLibrary { card: bear });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);

    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    assert!(g.can_view_hideaway(p, g.object_ref(bear)));
    assert!(!g.can_view_hideaway(p.other(), g.object_ref(bear)));
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .find(|object| object.id == bear)
            .unwrap()
            .name,
        "Bear Cub"
    );
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|object| object.id == bear)
    );

    let hidden = g.object_view(bear);
    assert_eq!(hidden.kinds, 0);
    assert!(!hidden.has_subtype("Bear"));
    assert_eq!(g.object_mana_value(bear), 0);
    let filter = CountFilter::exile(CastRelation::You, 0);
    let count = StatValue::Count(filter);
    assert_eq!(g.stat_value(count, g.object_ref(swarm), p), 1);
    assert!(Game::count_object_matches(
        filter,
        g.object_ref(swarm),
        p,
        bear,
        &g.state.objects[bear as usize],
        &|_| panic!("an untyped count must not query subtypes"),
        &|_, _| panic!("an untyped count must not query card types"),
    ));

    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 6];
    let cast_swarm = Action::AnnounceCast { card: swarm };
    reject(&mut g, cast_swarm.clone());
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| { matches!(a, Action::Cast { card, .. } if *card == swarm) })
    );

    g.reveal_hideaway_object(g.object_ref(bear));
    let revealed = g.object_view(bear);
    assert_eq!(revealed.kinds, 1);
    assert!(revealed.has_subtype("Bear"));
    assert_eq!(g.object_mana_value(bear), 2);
    assert_eq!(g.stat_value(count, g.object_ref(swarm), p), 1);
    act(&mut g, cast_swarm);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(swarm).zone, Zone::Stack);
}

#[test]
fn an_exiled_face_down_spell_uses_its_cast_face_to_check_protection_and_funding() {
    let player = Player::P0;
    let mut game = scenario(player);
    let robbery = put(&mut game, player, "Outrageous Robbery", Zone::Hand);
    let spell = put(
        &mut game,
        player.other(),
        "Seized from Slumber",
        Zone::Library,
    );
    let elenda = put(
        &mut game,
        player.other(),
        "Elenda, Saint of Dusk",
        Zone::Battlefield,
    );
    let eligible = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[elenda as usize].tapped = true;
    game.state.players[player.index()].mana = [0, 0, 3, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: robbery });
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(spell).kinds, 0);

    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    let announce = Action::AnnounceExile { card: spell };
    reject(&mut game, announce.clone());
    game.state.objects[eligible as usize].tapped = true;
    act(&mut game, announce);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(elenda),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(eligible),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Graveyard);
}

const PROCESS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayProcessExiled { amount: 1, skip: 1 },
            Instruction::gain_life(5),
        ],
    ),
    ..CardRules::EMPTY
};

fn process_exile_with_replacement(
    name: &str,
    face_down: bool,
    replacement: Option<&str>,
    destination: Zone,
) {
    let processor = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(processor, &PROCESS)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    if let Some(name) = replacement {
        put(&mut game, owner, name, Zone::Battlefield);
    }
    let processor = spawn(&mut game, player, processor, Zone::Hand);
    let card = put(&mut game, owner, name, Zone::Exile);
    let exiled = game.object_ref(card);
    if face_down {
        game.remember_face_down_exile(exiled, 0, None);
    }
    cast(&mut game, processor, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let view = game.observe(player);
    let choice = view.processor_choice.unwrap();
    let action = if face_down {
        assert!(choice.cards.is_empty());
        assert_eq!(choice.piles.len(), 1);
        assert_eq!(choice.piles[0].remaining, 1);
        assert!(view.objects.iter().all(|o| o.reference != exiled));
        Action::ProcessExiledPile {
            pile: choice.piles[0].pile,
        }
    } else {
        assert_eq!(choice.cards, [exiled]);
        assert!(choice.piles.is_empty());
        Action::ProcessExiledCard { object: exiled }
    };
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    let mut branch = game.clone();
    branch.apply_index(player, view.revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), branch.snapshot());
    let moved = game.object_view(card);
    assert_eq!((moved.zone, moved.owner), (destination, owner));
    assert_ne!(moved.reference, exiled);
    assert!(!game.exiled_face_down(moved.reference));
    assert_eq!(game.observe(player).players[player.index()].life, 25);
}

#[test]
fn processing_a_face_down_colossus_suppresses_its_own_replacement() {
    for (face_down, replacement, destination) in [
        (true, None, Zone::Graveyard),
        (false, None, Zone::Library),
        (true, Some("Rest in Peace"), Zone::Exile),
    ] {
        process_exile_with_replacement("Darksteel Colossus", face_down, replacement, destination);
    }
}

#[test]
fn processing_face_down_cards_does_not_match_printed_types_or_cycling() {
    for (card, provider) in [
        ("Negate", "Dryad Militant"),
        ("Cast Out", "Abandoned Sarcophagus"),
    ] {
        process_exile_with_replacement(card, true, Some(provider), Zone::Graveyard);
        process_exile_with_replacement(card, false, Some(provider), Zone::Exile);
    }
}

const ENTRY_PROCESSOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        entry_processor: Some(EntryProcessorSpec {
            amount: 2,
            kind: CounterKind::PlusOne,
            counters: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn unavailable_processor_entries_scale_with_entrant_and_arena_counts() {
    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &ENTRY_PROCESSOR)]);
    let active = Player::P0;
    for (entrants, unrelated) in [(32, 64), (128, 64), (32, 256), (128, 256)] {
        let mut game = scenario(active);
        for _ in 0..unrelated {
            spawn(&mut game, active, Card::Forest, Zone::Graveyard);
        }
        spawn(&mut game, active.other(), Card::Island, Zone::Exile);
        let ids: Vec<_> = (0..entrants)
            .map(|i| {
                let owner = if i % 2 == 0 { active } else { active.other() };
                spawn(&mut game, owner, card, Zone::Graveyard)
            })
            .collect();
        let moves = ids
            .iter()
            .map(|&id| game.entry_move(id, Zone::Battlefield, false))
            .collect();
        game.stage_entries(moves, None);
        let mut staged = game.clone();
        Game::limit_next_legality_check(6 * entrants + 2 * game.state.objects.len() + 32);
        assert_eq!(
            game.check_work(|| staged.advance_entry_processing()),
            Some(false)
        );
        let batch = staged.state.entry_batch.as_ref().unwrap();
        assert!(batch.moves.iter().all(|movement| {
            movement.early_entry_choice
                == Some(entry_tap::EarlyEntryChoice::ProcessorFinished(None))
        }));
        assert!(!staged.advance_entries());
        for id in ids {
            assert_eq!(staged.object_view(id).zone, Zone::Battlefield);
            assert_eq!(staged.counter_count(id, CounterKind::PlusOne), 0);
        }
    }
}

#[test]
fn processor_entry_passes_keep_selected_and_active_player_precedence() {
    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &ENTRY_PROCESSOR)]);
    let active = Player::P0;
    let other = active.other();
    let mut game = scenario(active);
    for owner in [active, other] {
        for _ in 0..2 {
            spawn(&mut game, owner, Card::Island, Zone::Exile);
        }
    }
    let ids =
        [other, active, other, active].map(|owner| spawn(&mut game, owner, card, Zone::Graveyard));
    let mut moves = ids.map(|id| game.entry_move(id, Zone::Battlefield, false));
    moves[2].entry_replacement_selected = true;
    game.stage_entries(moves.into(), None);
    assert!(game.advance_entry_processing());

    for (controller, id) in [(other, ids[2]), (active, ids[1])] {
        let Pending::ProcessExile { player, selection } = &game.state.pending else {
            panic!("expected entry Processor choice");
        };
        assert_eq!(*player, controller);
        let processor::Continuation::Entry { entrant, .. } = selection.continuation else {
            panic!("expected as-entry payment");
        };
        assert_eq!(entrant, game.object_ref(id));
        let options = game.observe(controller).processor_choice.unwrap();
        assert_eq!(options.cards.len(), 2);
        for object in options.cards {
            act(&mut game, Action::ProcessExiledCard { object });
        }
    }

    assert!(game.state.entry_batch.is_none());
    for (id, counters) in ids.into_iter().zip([0, 4, 4, 0]) {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), counters);
    }
}

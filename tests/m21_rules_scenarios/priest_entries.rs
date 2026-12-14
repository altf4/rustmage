//! Projected entry replacements and actual cast receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PRIEST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExileUncastCreatureEntries],
    }],
    ..CardRules::EMPTY
};

const DEVOURER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: 1,
            counters_per_permanent: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn priest_observes_projected_entries_from_the_prebatch_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let companion = put(&mut game, enemy, "Grizzly Bears", Zone::Hand);
    game.stage_entries(
        [priest, companion]
            .map(|id| game.entry_move(id, Zone::Battlefield, false))
            .to_vec(),
        None,
    );
    assert!(!game.advance_entries());
    for id in [priest, companion] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }

    let other_priest = put(&mut game, enemy, "Hill Giant", Zone::Hand);
    let raw = game.move_object(other_priest, Zone::Battlefield);
    assert!(raw.moved && !raw.was_cast);
    assert_eq!(raw.destination, Zone::Exile);

    // This physical creature is entering as a noncreature artifact.
    let artifact = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let mut entry = game.entry_move(artifact, Zone::Battlefield, true);
    entry.artifact_return = true;
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert!(!game.object_view(artifact).is_creature());

    // Spark Rupture makes the planeswalker a creature using its starting
    // loyalty counters in the pre-entry characteristic world.
    put(&mut game, enemy, "Spark Rupture", Zone::Battlefield);
    let walker = put(
        &mut game,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Graveyard,
    );
    game.stage_entries(
        vec![game.entry_move(walker, Zone::Battlefield, false)],
        None,
    );
    assert!(!game.advance_entries());
    assert_eq!(game.object_view(walker).zone, Zone::Exile);

    let exact_priest = game.object_ref(priest);
    game.remove_abilities_exact(
        &[exact_priest],
        exact_priest,
        player,
        AnimationDuration::EndOfTurn,
    );
    let unaffected = put(&mut game, enemy, "Bear Cub", Zone::Hand);
    game.move_object(unaffected, Zone::Battlefield);
    assert_eq!(game.object_view(unaffected).zone, Zone::Battlefield);
}

#[test]
fn priest_distinguishes_uncast_returns_casts_and_permanent_spell_copies() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let returning = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, player, "Recommission", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(returning)));
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    assert_eq!(game.object_view(returning).zone, Zone::Exile);

    // A discard replacement can create an uncast entry effect too.
    let baloth = put(&mut game, player, "Obstinate Baloth", Zone::Hand);
    game.discard_batch_caused(&[baloth], None, Some(player.other()));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(baloth).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);

    let actual = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let duplicate = put(&mut game, player, "Double Major", Zone::Hand);
    cast(&mut game, actual, None);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, duplicate, Some(Target::Spell(actual)));
    settle(&mut game);
    assert_eq!(game.object_view(actual).zone, Zone::Battlefield);
    assert!(game.state.objects[actual as usize].entered_from_cast_spell);
    let copies: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, row)| row.zone == Zone::Battlefield)
        .map(|(id, _)| game.object_view(id as CardId))
        .filter(ObjectView::is_token)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].card, Card::GrizzlyBears);
    assert!(!game.state.objects[copies[0].id as usize].entered_from_cast_spell);
    game.move_object(actual, Zone::Graveyard);
    game.move_object(actual, Zone::Battlefield);
    assert_eq!(game.object_view(actual).zone, Zone::Exile);

    let paid = put(&mut game, player, "Tenacious Underdog", Zone::Graveyard);
    let paid_reference = game.object_ref(paid);
    act(
        &mut game,
        Action::AnnounceBlitz {
            object: paid_reference,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Battlefield);
    assert!(game.state.objects[paid as usize].entered_from_cast_spell);
}

#[test]
fn devour_or_external_exile_may_be_applied_first_to_an_uncast_entry() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRIEST), (Card::GrizzlyBears, &DEVOURER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let fodder = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let companion = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let external = Action::ChooseEntryReplacement {
        source: game.object_ref(priest),
        intrinsic: false,
    };
    let devour = Action::ChooseEntryReplacement {
        source: game.object_ref(entrant),
        intrinsic: true,
    };
    game.stage_entries(
        [entrant, companion]
            .map(|id| game.entry_move(id, Zone::Battlefield, false))
            .to_vec(),
        None,
    );
    assert!(game.advance_entries());
    assert_eq!(
        game.observe(player)
            .entry_replacement_order
            .unwrap()
            .entrant,
        game.object_ref(entrant)
    );
    assert!(game.legal_actions().contains(&devour));
    assert!(game.legal_actions().contains(&external));
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == devour)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, devour);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let devour_picks = game.observe(player).entry_devour.unwrap().candidates;
    assert_eq!(
        devour_picks,
        [game.object_ref(priest), game.object_ref(fodder)]
    );
    reject(&mut game, external.clone());
    let mut devour_other = game.clone();
    let other = devour_other.object_ref(fodder);
    act(
        &mut devour_other,
        Action::ChooseEntryDevour { object: other },
    );
    act(&mut devour_other, Action::FinishEntryDevour);
    assert_eq!(devour_other.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(devour_other.object_view(entrant).zone, Zone::Exile);
    assert_eq!(devour_other.object_view(companion).zone, Zone::Exile);

    let consumed = game.object_ref(priest);
    act(&mut game, Action::ChooseEntryDevour { object: consumed });
    act(&mut game, Action::FinishEntryDevour);
    assert_eq!(game.object_view(priest).zone, Zone::Graveyard);
    assert_eq!(game.object_view(fodder).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.object_view(companion).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 2);

    indexed.restore(&saved).unwrap();
    act(&mut indexed, external);
    assert_eq!(indexed.object_view(priest).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(fodder).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(entrant).zone, Zone::Exile);
    assert_eq!(indexed.object_view(companion).zone, Zone::Exile);
}

#[test]
fn a_copy_entry_changes_the_available_replacements_before_ordering_them() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRIEST), (Card::GrizzlyBears, &DEVOURER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let model = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let clone = put(&mut game, player, "Moritte of the Frost", Zone::Graveyard);
    game.stage_entries(vec![game.entry_move(clone, Zone::Battlefield, false)], None);
    assert!(game.advance_entries());
    assert!(matches!(game.state.pending, Pending::EntryCopy { .. }));

    let mut creature = game.clone();
    let reference = creature.object_ref(model);
    act(
        &mut creature,
        Action::ChooseEntryCopy {
            object: Some(reference),
        },
    );
    assert!(creature.observe(player).entry_replacement_order.is_some());
    let source = creature.object_ref(priest);
    act(
        &mut creature,
        Action::ChooseEntryReplacement {
            source,
            intrinsic: false,
        },
    );
    assert_eq!(creature.object_view(clone).zone, Zone::Exile);

    let reference = game.object_ref(land);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(reference),
        },
    );
    assert_eq!(game.object_view(clone).zone, Zone::Battlefield);
    assert!(!game.object_view(clone).is_creature());
    assert!(game.observe(player).entry_replacement_order.is_none());
}

//! Exact linked graveyard exile and a finite, timing-sensitive free creature cast.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LINKED_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileGraveyardCreaturesUntilSourceLeaves {
            maximum_mana_value: 3,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantLinkedExileFreeCreatureAllowance],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const SACRIFICE_FEE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn to_graveyard(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    game.move_object(card, Zone::Graveyard);
    card
}

fn cast_source(game: &mut Game, player: Player, definition: Card) -> CardId {
    let source = spawn(game, player, definition, Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    cast(game, source, None);
    source
}

fn enter(game: &mut Game, player: Player, definition: Card) -> CardId {
    let source = cast_source(game, player, definition);
    settle(game);
    source
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, player: Player, source: CardId) -> u64 {
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card, ability: 0, .. } | Action::AnnounceActivate { card, ability: 0, .. }
                if *card == source
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    game.state.stack.last().unwrap().id
}

fn offer(game: &Game, card: CardId, allowance: u64, face: CastFace) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(card),
        allowance,
        face,
        flash_surcharge: false,
    }
}

#[test]
fn a_free_creature_allowance_is_exact_obeys_timing_and_spends_on_commit() {
    let definition = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &LINKED_GRANT)]);
    let player = Player::P0;
    let rival = player.other();
    let mut game = scenario(player);
    let creature = to_graveyard(&mut game, player, "Grizzly Bears");
    let adventure = to_graveyard(&mut game, player, "Questing Druid");
    let x_spell = to_graveyard(&mut game, player, "Wildwood Scourge");
    let flash = to_graveyard(&mut game, player, "Faerie Mastermind");
    let excluded_large = to_graveyard(&mut game, player, "Hill Giant");
    let excluded_noncreature = to_graveyard(&mut game, player, "Shock");
    let excluded_owner = to_graveyard(&mut game, rival, "Bear Cub");
    let source = enter(&mut game, player, definition);
    for card in [creature, adventure, x_spell, flash] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [excluded_large, excluded_noncreature, excluded_owner] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }

    let resolution = activate(&mut game, player, source);
    settle(&mut game);
    let observation = game.observe(player);
    let [grant] = observation.paid_exile_allowances.as_slice() else {
        panic!("one resolved allowance");
    };
    assert!(grant.free_creature);
    assert_eq!(
        (grant.source, grant.resolution),
        (game.object_ref(source), resolution)
    );
    assert_eq!(grant.objects.len(), 4);
    assert_eq!(grant.expiry, ExilePlayExpiry::Turn(game.state.turn));
    let allowance = grant.id;
    let normal_adventure = offer(&game, adventure, allowance, CastFace::Normal);
    let instant_adventure = offer(&game, adventure, allowance, CastFace::Adventure);
    assert!(game.legal_actions().contains(&normal_adventure));
    reject(&mut game, instant_adventure);
    reject(
        &mut game,
        Action::AnnounceExileFree {
            card: x_spell,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    let mut off_turn = game.clone();
    off_turn.state.active = rival;
    off_turn.state.step = Step::End;
    reject(&mut off_turn, normal_adventure);
    assert!(off_turn.legal_actions().contains(&offer(
        &off_turn,
        flash,
        allowance,
        CastFace::Normal
    )));

    let mut moved = game.clone();
    moved.move_object(creature, Zone::Graveyard);
    moved.move_object(creature, Zone::Exile);
    let offer_new_incarnation = offer(&moved, creature, allowance, CastFace::Normal);
    reject(&mut moved, offer_new_incarnation);
    assert_eq!(
        moved.observe(player).paid_exile_allowances[0].objects.len(),
        3
    );
    assert!(
        !moved.observe(player).paid_exile_allowances[0]
            .objects
            .contains(&moved.object_ref(creature))
    );

    game.state.players[player.index()].mana = [0; 6];
    let snapshot = game.snapshot();
    let proposal = offer(&game, x_spell, allowance, CastFace::Normal);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == proposal)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, proposal);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.observe(player).paid_exile_allowances[0].remaining, 1);
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(0));
    assert_eq!(spell.cast.unwrap().method, CastMethod::Free);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    indexed.restore(&snapshot).unwrap();
    assert_eq!(
        indexed.observe(player).paid_exile_allowances[0].remaining,
        1
    );

    indexed.state.step = Step::End;
    for _ in 0..12 {
        if indexed.state.turn > game.state.turn {
            break;
        }
        act(&mut indexed, Action::Pass);
    }
    assert!(indexed.state.turn > game.state.turn);
    assert!(indexed.observe(player).paid_exile_allowances.is_empty());
}

#[test]
fn separate_activations_keep_their_uses_and_the_exact_source_returns_cards_without_a_stack() {
    let definition = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &LINKED_GRANT),
        (Card::GrizzlyBears, &SACRIFICE_FEE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let fee_spell = to_graveyard(&mut game, player, "Grizzly Bears");
    let normal_spell = to_graveyard(&mut game, player, "Bear Cub");
    let untouched = to_graveyard(&mut game, player, "Questing Druid");
    let source = enter(&mut game, player, definition);

    let mut missing_source = game.clone();
    activate(&mut missing_source, player, source);
    let ability = missing_source.state.stack.last().unwrap().id;
    missing_source.move_object(source, Zone::Graveyard);
    assert_eq!(missing_source.state.stack.last().unwrap().id, ability);
    for card in [fee_spell, normal_spell, untouched] {
        assert_eq!(missing_source.object_view(card).zone, Zone::Graveyard);
    }
    settle(&mut missing_source);
    let view = missing_source.observe(player);
    assert_eq!(view.paid_exile_allowances.len(), 1);
    assert!(view.paid_exile_allowances[0].objects.is_empty());

    activate(&mut game, player, source);
    settle(&mut game);
    game.state.objects[source as usize].tapped = false;
    activate(&mut game, player, source);
    game.phase_out_batch(&[source]);
    let unrelated = put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.move_object(unrelated, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(untouched).zone, Zone::Exile);
    let observation = game.observe(player);
    let [first, second] = observation.paid_exile_allowances.as_slice() else {
        panic!("two independent allowances");
    };
    assert_ne!(first.resolution, second.resolution);
    let (first, second) = (first.id, second.id);
    let unpaid_fee = offer(&game, fee_spell, first, CastFace::Normal);
    reject(&mut game, unpaid_fee);
    let fodder = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    let remains = game.object_ref(fodder);
    let cast_fee = offer(&game, fee_spell, first, CastFace::Normal);
    act(&mut game, cast_fee);
    act(&mut game, Action::ChooseAdditionalCost { object: remains });
    pay(&mut game);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.observe(player).paid_exile_allowances[0].id, second);
    let cast_normal = offer(&game, normal_spell, second, CastFace::Normal);
    act(&mut game, cast_normal);
    pay(&mut game);
    settle(&mut game);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    game.phase_in_for_untap(player);
    game.move_object(source, Zone::Graveyard);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(untouched).zone, Zone::Graveyard);
    for card in [fee_spell, normal_spell] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn activation_in_response_to_entry_can_spend_on_cards_linked_later() {
    let definition = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &LINKED_GRANT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let foreign_link = to_graveyard(&mut game, player, "Goblin Piker");
        let other_source = enter(&mut game, player, definition);
        assert_eq!(game.object_view(foreign_link).zone, Zone::Exile);

        let creature = to_graveyard(&mut game, player, "Grizzly Bears");
        let second = to_graveyard(&mut game, player, "Bear Cub");
        let source = cast_source(&mut game, player, definition);
        pass_pair(&mut game);
        let source_ref = game.object_ref(source);
        assert_ne!(source_ref, game.object_ref(other_source));
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        let [entry] = game.state.stack.as_slice() else {
            panic!("waiting for the source's entry trigger");
        };
        let entry = entry.id;
        let activation = activate(&mut game, player, source);
        assert_ne!(entry, activation);
        assert_eq!(game.state.stack.len(), 2);
        pass_pair(&mut game);
        assert_eq!(game.state.stack.last().unwrap().id, entry);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        let observed = game.observe(player);
        let [grant] = observed.paid_exile_allowances.as_slice() else {
            panic!("the activation already granted an allowance");
        };
        assert_eq!(
            (grant.source, grant.resolution, grant.remaining),
            (source_ref, activation, 1)
        );
        assert!(grant.objects.is_empty());
        assert_eq!(
            game.observe(player.other()).paid_exile_allowances,
            observed.paid_exile_allowances
        );
        let allowance = grant.id;
        let wrong_source = offer(&game, foreign_link, allowance, CastFace::Normal);
        reject(&mut game, wrong_source);

        let before_links = game.snapshot();
        let mut blinked = game.clone();
        blinked.move_object(source, Zone::Hand);
        settle(&mut blinked);
        assert_eq!(blinked.object_view(creature).zone, Zone::Graveyard);
        blinked.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        cast(&mut blinked, source, None);
        settle(&mut blinked);
        assert_ne!(blinked.object_ref(source), source_ref);
        assert_eq!(blinked.object_view(creature).zone, Zone::Exile);
        assert!(
            blinked.observe(player).paid_exile_allowances[0]
                .objects
                .is_empty()
        );
        let new_source = offer(&blinked, creature, allowance, CastFace::Normal);
        reject(&mut blinked, new_source);

        blinked.restore(&before_links).unwrap();
        settle(&mut blinked);
        settle(&mut game);
        assert_eq!(game.snapshot(), blinked.snapshot());
        let view = game.observe(player);
        assert_eq!(
            view.paid_exile_allowances[0].objects,
            [game.object_ref(creature), game.object_ref(second)]
        );
        let wrong_source = offer(&game, foreign_link, allowance, CastFace::Normal);
        reject(&mut game, wrong_source);

        let first_use = offer(&game, creature, allowance, CastFace::Normal);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == first_use)
            .unwrap();
        blinked
            .apply_index(player, blinked.revision(), index)
            .unwrap();
        act(&mut game, first_use);
        assert_eq!(game.observe(player).paid_exile_allowances[0].remaining, 1);
        pay(&mut game);
        pay(&mut blinked);
        settle(&mut game);
        settle(&mut blinked);
        assert_eq!(game.snapshot(), blinked.snapshot());
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second).zone, Zone::Exile);
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        let spent = offer(&game, second, allowance, CastFace::Normal);
        reject(&mut game, spent);
    }
}

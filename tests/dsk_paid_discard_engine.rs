//! Paid discard characteristics follow the exact successful cost event and its copies.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DRAW_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::IfPaidDiscardWasNonland { skip: 1 },
            Instruction::DamagePlayers(PlayerSet::Opponent, 2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Discard,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn discard(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn receipt(game: &Game) -> PaidAdditionalCostView {
    *game
        .state
        .stack
        .last()
        .unwrap()
        .paid_additional_cost
        .as_deref()
        .expect("committed paid discard")
}

#[test]
fn the_selected_card_is_private_until_payment_and_its_frozen_type_survives_restore() {
    let _rules = fixture_rules::activate(&[(card("Seize the Spoils"), &DRAW_DAMAGE)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Seize the Spoils", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    let enemy = put(&mut game, opponent, "Shock", Zone::Hand);
    let anchor = put(&mut game, player, "Deeproot Pilgrimage", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Savannah Lions", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: game.object_ref(anchor),
        exiled: game.object_ref(foreign),
        return_zone: Zone::Battlefield,
    });
    // An aborted cast restores the hand while retaining the spell's public identity.
    let mut expected_abort = game.clone();
    expected_abort.state.known_hand.push(game.object_ref(spell));
    act(&mut game, Action::AnnounceCast { card: spell });
    let invalid = discard(&game, enemy);
    reject(&mut game, invalid);

    let nonland = discard(&game, creature);
    let land_choice = discard(&game, land);
    let revision = game.revision();
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == nonland)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, nonland);
    let mut aborted = raw.clone();
    assert!(aborted.state.cast_rollback.is_some());
    aborted.finish_cast_rollback(false);
    assert_eq!(aborted.snapshot(), expected_abort.snapshot());

    game.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    assert!(game.observe(opponent).additional_cost.is_none());
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|object| object.id != creature)
    );
    assert!(
        game.state
            .announcing
            .as_ref()
            .unwrap()
            .item
            .paid_additional_cost
            .is_none()
    );

    game.restore(&saved).unwrap();
    assert_eq!(
        game.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut game, land_choice);
    for (branch, paid, kinds, life) in [(&mut raw, creature, 1, 18), (&mut game, land, 2, 20)] {
        pay(branch);
        assert_eq!(branch.object_view(paid).zone, Zone::Graveyard);
        assert_eq!(receipt(branch).discarded_kinds, Some(kinds));
        branch.move_object(paid, Zone::Exile);
        settle(branch);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            2
        );
        assert_eq!(branch.state.players[opponent.index()].life, life);
    }
}

#[test]
fn competing_discard_replacements_commit_the_same_types_for_exile_or_reveal_shuffle() {
    let _rules = fixture_rules::activate(&[(card("Seize the Spoils"), &DRAW_DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Seize the Spoils", Zone::Hand);
    let shuffler = put(&mut game, player, "Progenitus", Zone::Hand);
    put(&mut game, opponent, "Rest in Peace", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    let choose_discard = discard(&game, shuffler);
    act(&mut game, choose_discard);
    pay(&mut game);
    assert_eq!(game.actor(), Some(player));
    assert!(game.observe(player).zone_replacement_choice.is_some());
    assert!(game.observe(opponent).zone_replacement_choice.is_none());

    for (effect, zone) in [
        (ZoneReplacementKind::Exile, Zone::Exile),
        (ZoneReplacementKind::RevealShuffle, Zone::Library),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        assert_eq!(branch.object_view(shuffler).zone, zone);
        assert_eq!(receipt(&branch).discarded_kinds, Some(1));
        if effect == ZoneReplacementKind::RevealShuffle {
            assert!(
                branch.observe(opponent).zone_reveals.iter().any(|reveal| {
                    reveal.card == card("Progenitus") && reveal.from == Zone::Hand
                })
            );
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[opponent.index()].life, 18);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            2
        );
    }
}

#[test]
fn a_spell_copy_keeps_its_original_discard_receipt_without_paying_it_again() {
    let _rules = fixture_rules::activate(&[
        (card("Seize the Spoils"), &DRAW_DAMAGE),
        (card("Opt"), &COPY),
    ]);
    let player = Player::P1;
    for (name, life) in [("Bear Cub", 16), ("Forest", 20)] {
        let mut game = scenario(player);
        let original = put(&mut game, player, "Seize the Spoils", Zone::Hand);
        let paid = put(&mut game, player, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: original });
        let choose_discard = discard(&game, paid);
        act(&mut game, choose_discard);
        pay(&mut game);
        let before = receipt(&game);

        let copy = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, copy, Some(Target::Spell(original)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let item = game.state.stack.last().unwrap();
        assert!(item.is_copy);
        assert_eq!(item.cast.unwrap().payment, [0; 6]);
        assert_eq!(receipt(&game), before);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
        assert_eq!(
            game.state.players[player.index()].cards_discarded_this_turn,
            1
        );
        assert_eq!(game.state.players[player.other().index()].life, life);
    }
}

#[test]
fn moving_an_unrevealed_card_to_a_hidden_destination_does_not_expose_its_types() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hidden = put(&mut game, player, "Bear Cub", Zone::Hand);
    let library_move = game.move_object(hidden, Zone::Library);
    assert_eq!(game.discarded_card_kinds(&library_move), None);

    let hidden = put(&mut game, player, "Forest", Zone::Hand);
    let exile_move = game.move_object(hidden, Zone::Exile);
    assert_eq!(game.discarded_card_kinds(&exile_move), Some(2));
    game.remember_face_down_exile(exile_move.after, 1 << player.index(), None);
    assert_eq!(game.discarded_card_kinds(&exile_move), None);
}

const MADNESS_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        })],
    }],
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn start_madness_cost(game: &mut Game, player: Player) -> (CardId, CardId) {
    let parent = put(game, player, "Seize the Spoils", Zone::Hand);
    let subject = put(game, player, "Arbiter of Woe", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    act(game, Action::AnnounceCast { card: parent });
    let select = discard(game, subject);
    act(game, select);
    (parent, subject)
}

fn pass_once_each(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn madness_discard_cost_preserves_privacy_and_the_offer_can_convoke_before_the_parent() {
    let _rules = fixture_rules::activate(&[
        (card("Seize the Spoils"), &DRAW_DAMAGE),
        (card("Arbiter of Woe"), &MADNESS_CREATURE),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let black = put(&mut game, player, "Sanguine Syphoner", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let (parent, subject) = start_madness_cost(&mut game, player);
    let in_hand = game.object_ref(subject);
    assert_eq!(game.object_view(subject).zone, Zone::Hand);
    assert!(game.observe(opponent).additional_cost.is_none());
    assert!(
        !game
            .observe(opponent)
            .objects
            .iter()
            .any(|object| object.id == subject)
    );
    assert!(game.state.pending_triggers.is_empty());

    pay(&mut game);
    let exiled = game.object_ref(subject);
    assert_ne!(in_hand, exiled);
    assert_eq!(game.object_view(subject).zone, Zone::Exile);
    assert_eq!(
        game.state.players[player.index()].cards_discarded_this_turn,
        1
    );
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack[0].source.unwrap().id, parent);
    assert_eq!(
        game.state.stack[0]
            .paid_additional_cost
            .as_ref()
            .unwrap()
            .discarded_kinds,
        Some(1)
    );
    assert_eq!(game.state.stack[1].source.unwrap().object, exiled);
    pass_once_each(&mut game);

    let accept = Action::CastExiledDuringResolution {
        object: exiled,
        face: CastFace::Normal,
    };
    assert!(game.observe(opponent).resolution_free_casts.is_none());
    assert_eq!(
        game.observe(player)
            .resolution_free_casts
            .unwrap()
            .remaining,
        [exiled]
    );
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .any(|object| object.reference == exiled)
    );
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: in_hand,
            face: CastFace::Normal,
        },
    );
    let root = game.snapshot();
    assert_eq!(game.apply(opponent, accept.clone()), Err(Error::WrongActor));
    assert_eq!(game.snapshot(), root);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &accept)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, accept);
    assert_eq!(game.snapshot(), indexed.snapshot());

    act(&mut game, Action::BeginConvoke);
    for (id, contribution) in [
        (black, convoke::ConvokeContribution::Black),
        (first, convoke::ConvokeContribution::Generic),
        (second, convoke::ConvokeContribution::Generic),
    ] {
        let object = game.object_ref(id);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
    assert_eq!(spell.source.unwrap().id, subject);
    assert!(
        [black, first, second]
            .into_iter()
            .all(|id| game.object_view(id).tapped)
    );
    pass_once_each(&mut game);
    assert_eq!(game.object_view(subject).zone, Zone::Battlefield);
    assert_eq!(game.state.players[opponent.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);

    indexed.restore(&root).unwrap();
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(indexed.object_view(subject).zone, Zone::Graveyard);
    assert_eq!(indexed.state.stack.len(), 1);
    settle(&mut indexed);
    assert_eq!(indexed.state.players[opponent.index()].life, 18);
}

#[test]
fn madness_that_cannot_be_paid_moves_the_exact_unplayed_card_to_graveyard() {
    let _rules = fixture_rules::activate(&[
        (card("Seize the Spoils"), &DRAW_DAMAGE),
        (card("Arbiter of Woe"), &MADNESS_CREATURE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let (_, subject) = start_madness_cost(&mut game, player);
    pay(&mut game);
    assert_eq!(game.object_view(subject).zone, Zone::Exile);
    pass_once_each(&mut game);
    assert_eq!(game.object_view(subject).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.observe(player).resolution_free_casts.is_none());
    settle(&mut game);
}

#[test]
fn only_the_madness_replacement_enables_the_discarded_cards_cast() {
    let _rules = fixture_rules::activate(&[
        (card("Seize the Spoils"), &DRAW_DAMAGE),
        (card("Arbiter of Woe"), &MADNESS_CREATURE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let (_, subject) = start_madness_cost(&mut game, player);
    pay(&mut game);
    assert!(
        game.observe(player.other())
            .zone_replacement_choice
            .is_none()
    );
    assert_eq!(game.object_view(subject).zone, Zone::Hand);
    assert_eq!(
        game.observe(player)
            .zone_replacement_choice
            .unwrap()
            .choices,
        [ZoneReplacementKind::Exile, ZoneReplacementKind::Madness]
    );
    let root = game.snapshot();
    for (effect, stack_items) in [
        (ZoneReplacementKind::Exile, 1),
        (ZoneReplacementKind::Madness, 2),
    ] {
        game.restore(&root).unwrap();
        act(&mut game, Action::ChooseZoneReplacement { effect });
        assert_eq!(game.object_view(subject).zone, Zone::Exile);
        assert_eq!(game.state.stack.len(), stack_items);
        settle(&mut game);
        assert_eq!(game.object_view(subject).zone, Zone::Exile);
    }
}

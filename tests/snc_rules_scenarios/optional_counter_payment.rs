//! A resolving effect may take one counter from an exact controlled creature or walker.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SPIRIT: Card = Card::from_catalogue_id(5342);
const WARDEN: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRemoveCounterFromControlledPermanent {
                bearer_kinds: 1 | 64,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::CreateTokens {
                token: SPIRIT,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn pay_counter(game: &Game, card: CardId, counter: CounterKind) -> Action {
    Action::ChooseCreatureCounterCost {
        object: game.object_ref(card),
        counter,
    }
}

#[test]
fn entry_offers_the_sources_shields_or_the_walkers_loyalty_and_can_be_declined() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WARDEN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    let walker = put(
        &mut game,
        player,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 1);
    let poor_match = put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.add_counter(poor_match, CounterKind::Charge, 1);
    let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(opposing, CounterKind::Shield, 1);

    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.counter_count(source, CounterKind::Shield), 2);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
    for (card, counter) in [
        (walker, CounterKind::Charge),
        (poor_match, CounterKind::Charge),
        (opposing, CounterKind::Shield),
    ] {
        let invalid = pay_counter(&game, card, counter);
        reject(&mut game, invalid);
    }

    let saved = game.snapshot();
    let revision = game.revision();
    let loyalty = pay_counter(&game, walker, CounterKind::Loyalty);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == loyalty)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    let mut paid = game.clone();
    act(&mut paid, loyalty);
    assert_eq!(indexed.snapshot(), paid.snapshot());
    assert_eq!(paid.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(paid.counter_count(source, CounterKind::Shield), 2);
    assert_eq!(paid.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(paid.controlled_token_ids(player).count(), 1);

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    let own_shield = pay_counter(&indexed, source, CounterKind::Shield);
    act(&mut indexed, own_shield);
    assert_eq!(indexed.counter_count(source, CounterKind::Shield), 1);
    assert_eq!(indexed.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(
        indexed.state.players[player.index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(indexed.controlled_token_ids(player).count(), 1);

    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.counter_count(source, CounterKind::Shield), 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
}

#[test]
fn an_attack_with_no_eligible_counter_skips_the_entire_paid_branch() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WARDEN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    // The battlefield fixture has no entry event, so this source has no shields.
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.add_counter(land, CounterKind::PlusOne, 1);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.counter_count(land, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
}

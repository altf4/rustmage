//! Live loyalty restrictions and exact simultaneous artifact exile.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SUN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlaneswalkerLoyaltyActivationsProhibited],
    }],
    ..CardRules::EMPTY
};
const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};
const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    sorcery: true,
    ..ACTIVATION
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[LOYALTY, ACTIVATION],
    ..CardRules::EMPTY
};
const NONWALKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[LOYALTY],
    ..CardRules::EMPTY
};
const GRAVESTONE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            generic: 4,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::ExileSourceAndGraveyards(PlayerSet::Each),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn live_global_restriction_only_removes_planeswalker_loyalty_activations() {
    let sun = Card::from_name("Arcane Signet").unwrap();
    let walker = Card::from_name("Jace, the Perfected Mind").unwrap();
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(sun, &SUN), (walker, &WALKER), (bear, &NONWALKER)]);

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let artifact = spawn(&mut game, player.other(), sun, Zone::Battlefield);
        let own_walker = spawn(&mut game, player, walker, Zone::Battlefield);
        let creature = spawn(&mut game, player, bear, Zone::Battlefield);
        game.add_counter(own_walker, CounterKind::Loyalty, 3);
        let observation = game.observe(player);
        assert!(
            observation
                .players
                .iter()
                .all(|seat| seat.planeswalker_loyalty_prohibited)
        );
        reject(&mut game, activate(own_walker, 0));
        assert!(game.legal_actions().contains(&activate(own_walker, 1)));
        assert!(game.legal_actions().contains(&activate(creature, 0)));
        game.move_object(artifact, Zone::Graveyard);
        assert!(game.legal_actions().contains(&activate(own_walker, 0)));
    }
}

#[test]
fn graveyard_exile_uses_exact_source_and_draws_if_that_incarnation_has_left() {
    let gravestone = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(gravestone, &GRAVESTONE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, gravestone, Zone::Battlefield);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let count = game.state.players[player.index()].library.len();
    act(&mut game, activate(source, 0));
    pay(&mut game);
    let mut blinked = game.clone();
    blinked.move_object(source, Zone::Exile);
    blinked.move_object(source, Zone::Battlefield);

    settle(&mut game);
    settle(&mut blinked);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(blinked.object_view(source).zone, Zone::Battlefield);
    for branch in [&game, &blinked] {
        assert_eq!(branch.object_view(own).zone, Zone::Exile);
        assert_eq!(branch.object_view(enemy).zone, Zone::Exile);
        assert_eq!(
            branch.state.players[player.index()].library.len(),
            count - 1
        );
    }
}

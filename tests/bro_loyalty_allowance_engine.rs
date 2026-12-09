use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BASE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const TWICE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyTwice],
    }],
    ..BASE
};

fn announce_loyalty(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn two_loyalty_uses_belong_to_this_permanent_and_follow_its_current_abilities() {
    let printed = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let ordinary = Card::from_name("Kaito, Dancing Shadow").unwrap();
    let _rules = fixture_rules::activate(&[(printed, &TWICE), (ordinary, &BASE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, printed, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    assert_eq!(
        game.object_view(source).loyalty_uses_with_two_allowed,
        Some(0)
    );
    act(&mut game, announce_loyalty(source));
    pay(&mut game);
    settle(&mut game);
    let mut changed = game.clone();
    changed.apply_temporary_copy(
        changed.object_ref(source),
        CopyRecipe::new(ordinary),
        CopyDeadline::EndOfTurn,
    );
    reject(&mut changed, announce_loyalty(source));
    assert_eq!(
        changed.object_view(source).loyalty_uses_with_two_allowed,
        None
    );

    let mut changed_control = game.clone();
    changed_control.record_control(changed_control.object_ref(source), player.other(), None);
    assert_eq!(
        changed_control
            .object_view(source)
            .loyalty_twice_allowed_for,
        Some([true, false])
    );
    assert_eq!(
        changed_control
            .object_view(source)
            .loyalty_uses_with_two_allowed,
        Some(1)
    );
    act(&mut game, announce_loyalty(source));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(source).loyalty_uses_with_two_allowed,
        Some(2)
    );
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 6);
    reject(&mut game, announce_loyalty(source));
}

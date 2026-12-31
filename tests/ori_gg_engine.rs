//! Shared rules exercised by the green and multicolor Origins cards.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn a_color_targeting_restriction_can_apply_to_either_controllers_spells_and_abilities() {
    const PROTECTED: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CannotBeTargetedBySourcesWithoutColor(ChoiceColor::Green),
            ],
        }],
        ..CardRules::EMPTY
    };
    const TAP: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Tap(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PROTECTED), (Card::GrizzlyBears, &TAP)]);
    let red = 1 << ChoiceColor::Red.index();
    for same_controller in [true, false] {
        let player = Player::P0;
        let defender = if same_controller {
            player
        } else {
            player.other()
        };
        let mut game = scenario(player);
        let protected = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let growth = put(&mut game, player, "Giant Growth", Zone::Hand);

        let mut nongreen_spell = game.clone();
        act(&mut nongreen_spell, Action::AnnounceCast { card: shock });
        reject(&mut nongreen_spell, target(protected));
        act(&mut nongreen_spell, target(source));

        let mut green_spell = game.clone();
        cast(&mut green_spell, growth, Some(Target::Card(protected)));
        settle(&mut green_spell);
        assert_eq!(stats(&green_spell, protected), (8, 8));

        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let mut nongreen_ability = game.clone();
        nongreen_ability.set_color_effects(&[source], red, AnimationDuration::Permanent);
        act(&mut nongreen_ability, activate.clone());
        reject(&mut nongreen_ability, target(protected));

        act(&mut game, activate);
        act(&mut game, target(protected));
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        let mut loses_green = game.clone();
        loses_green.set_color_effects(&[source], red, AnimationDuration::Permanent);
        loses_green.move_object(source, Zone::Graveyard);
        settle(&mut loses_green);
        assert!(!loses_green.object_view(protected).tapped);

        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert!(game.object_view(protected).tapped);
    }
}

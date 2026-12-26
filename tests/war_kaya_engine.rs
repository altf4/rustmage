use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const KAYA: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::IgnoreOpposingCreatureHexproof],
    }],
    ..CardRules::EMPTY
};
const GUARDED: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::hexproof_from_color(ChoiceColor::Red),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelatedUnlessPayLife(2)],
    }],
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::protection_from_color(ChoiceColor::Red),
    ..CardRules::EMPTY
};

#[test]
fn a_hexproof_bypass_leaves_ward_and_protection_intact() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let defended = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &KAYA),
        (defended, &GUARDED),
        (Card::HillGiant, &PROTECTED),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let bearer = spawn(&mut game, player.other(), defended, Zone::Battlefield);
        let protected = spawn(
            &mut game,
            player.other(),
            Card::HillGiant,
            Zone::Battlefield,
        );
        let source = spawn(&mut game, player, provider, Zone::Battlefield);
        let shock = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let mut cannot_see = game.clone();
        cannot_see.move_object(source, Zone::Graveyard);
        act(&mut cannot_see, Action::AnnounceCast { card: shock });
        reject(
            &mut cannot_see,
            Action::ChooseTarget {
                target: Target::Card(bearer),
            },
        );
        act(&mut game, Action::AnnounceCast { card: shock });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(protected),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bearer),
            },
        );
        pay(&mut game);
        assert_eq!(game.state.stack.len(), 2);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let offer = game.observe(player).resolution_payment.unwrap();
        assert_eq!(offer.life, Some(2));
        act(&mut game, Action::DeclineResolutionLife);
        settle(&mut game);
        assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
        assert_eq!(game.object_view(bearer).damage, 0);
    }
}

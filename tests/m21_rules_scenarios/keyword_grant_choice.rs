use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const KEYWORDS: &[Keywords] = &[Keywords::DEATHTOUCH, Keywords::LIFELINK];
const GIFT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
            },
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: KEYWORDS,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn pump_then_choose_one_public_keyword_for_the_exact_creature_during_resolution() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &GIFT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let target = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let other = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    assert!(game.observe(player).keyword_choice.is_none());
    reject(&mut game, Action::ChooseKeyword { index: 0 });
    assert_eq!(stats(&game, target), (2, 2));

    let mut replaced = game.clone();
    replaced.move_object(target, Zone::Exile);
    replaced.move_object(target, Zone::Battlefield);
    settle(&mut replaced);
    assert!(replaced.observe(player).keyword_choice.is_none());
    assert_eq!(stats(&replaced, target), (2, 2));
    assert!(!replaced.keywords(target).contains(Keywords::DEATHTOUCH));
    assert!(!replaced.keywords(target).contains(Keywords::LIFELINK));

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    assert_eq!(stats(&game, target), (3, 3));
    let view = game.observe(player.other()).keyword_choice.unwrap();
    assert_eq!(view.player, player);
    assert_eq!(view.recipients, [game.object_ref(target)]);
    assert_eq!(view.choices.as_slice(), KEYWORDS);
    reject(&mut game, Action::ChooseKeyword { index: 2 });

    let checkpoint = game.snapshot();
    for index in [0, 1] {
        let action = Action::ChooseKeyword { index };
        let selected = KEYWORDS[usize::from(index)];
        let unselected = KEYWORDS[1 - usize::from(index)];
        let action_index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), action_index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert!(game.keywords(target).contains(selected));
        assert!(!game.keywords(target).contains(unselected));
        assert!(!game.keywords(other).contains(selected));
        assert_eq!(stats(&game, other), (2, 2));
        assert!(game.observe(player).keyword_choice.is_none());

        game.state.step = Step::End;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, player.other());
        assert!(!game.keywords(target).contains(selected));
        assert_eq!(stats(&game, target), (2, 2));
        game.restore(&checkpoint).unwrap();
    }
}

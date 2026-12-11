use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEBUFF: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::TargetStatsScaledUntilNextTurn {
            amount: AmountValue::Stat(StatValue::DistinctManaValues(CountFilter {
                zone: CountZone::Graveyard,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: true,
            })),
            power: -1,
            toughness: 0,
        }],
    ),
    ..CardRules::EMPTY
};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::creature_you_control(),
                predicate: &TargetPredicate::OtherThanSource,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ChooseGrantKeywordsToSourceAndTargets(&[
            Keywords::FIRST_STRIKE,
            Keywords::LIFELINK,
        ])],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_resolving_amount_stays_frozen_until_the_casters_next_turn() {
    let definition = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DEBUFF)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(stats(&game, target), (2, 4));

    game.move_object(land, Zone::Exile);
    game.expire_next_turn_stats(player.other());
    assert_eq!(stats(&game, target), (2, 4));
    game.expire_next_turn_stats(player);
    assert_eq!(stats(&game, target), (4, 4));
}

#[test]
fn one_keyword_choice_grants_to_source_and_target_and_handles_a_departing_source() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ATTACKER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let mut departed = game.clone();
    departed.move_object(source, Zone::Exile);
    for branch in [&mut game, &mut departed] {
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        act(branch, Action::ChooseKeyword { index: 1 });
        assert!(branch.keywords(target).contains(Keywords::LIFELINK));
    }
    assert!(game.keywords(source).contains(Keywords::LIFELINK));
    assert!(!departed.keywords(source).contains(Keywords::LIFELINK));
}

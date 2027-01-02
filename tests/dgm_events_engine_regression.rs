use crate::{passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

#[test]
fn resolving_spells_expose_a_bounded_mana_combination_domain() {
    const SPLIT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Combination {
                mask: colors::ALL,
                amount: 6,
            })],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &SPLIT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let space = game.legal_action_space();
    assert!(space.manual_actions);
    assert_eq!(space.mana_combination.map(|view| view.amount), Some(6));
    assert!(space.choices.len() <= 6);
    let mixed = Action::ChooseMana {
        production: [1, 1, 1, 1, 2, 0],
    };
    assert!(!space.choices.contains(&mixed));
    act(&mut game, mixed);
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn casting_prohibition_retains_the_controller_of_a_countered_spell() {
    const FORBID: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[
                Instruction::Counter,
                Instruction::ProhibitPlayersCastingThisTurn(PlayerSet::TargetController),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Cancel").unwrap(), &FORBID)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let later = put(&mut game, p, "Shock", Zone::Hand);
    let counter = put(&mut game, p.other(), "Cancel", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: later });
}

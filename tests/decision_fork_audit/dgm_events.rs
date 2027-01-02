use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const DELAY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[
                Instruction::RememberCount(AmountValue::TargetSpellManaValue(0)),
                Instruction::Counter,
                Instruction::ScheduleStepWithCount {
                    step: TriggerStep::Main1,
                    relation: CastRelation::You,
                    ability: 0,
                },
            ],
        ),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::add_mana(
                ManaUnit::Combination,
                AmountValue::MovedCount,
            )],
        )],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Colossal Dreadmaw", "Cancel"])
        .rules("Cancel", &DELAY)
        .start(audit);
    let target = t.id("Colossal Dreadmaw");
    t.cast("Colossal Dreadmaw", None);
    t.cast("Cancel", Some(Target::Spell(target)));
    t.pass();
    assert_eq!(t.game().observe(P1).delayed_steps.unwrap().len(), 1);
    t.until(K::EffectMana);
    assert_eq!(t.game().actor(), Some(P0));
    assert_eq!(t.game().state.step, Step::Main1);
    let domain = t.game().mana_combination_choice().unwrap();
    assert_eq!(domain.amount, 6);
    assert!(!domain.guided);
    assert!(t.game().observe(P1).mana_combination.is_none());
    t.raw(
        Action::ChooseMana {
            production: [1, 1, 1, 1, 2, 0],
        },
        Action::ChooseMana { production: [1; 6] },
    );
    t.act(Action::ChooseMana {
        production: [0, 0, 0, 0, 6, 0],
    });
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().state.players[0].mana, [0, 0, 0, 0, 6, 0]);
}

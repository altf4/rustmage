const fn subtype_count(subtype: &'static str) -> AmountValue {
    AmountValue::Stat(StatValue::Count(CountFilter {
        subtype: Some(subtype),
        ..CountFilter::controlled(0)
    }))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::AddCounters {
                        kind: CounterKind::PlusOne,
                        amount: subtype_count("Elf"),
                        remember: false,
                    },
                ),
                Instruction::Draw(PlayerSet::Controller, subtype_count("Wolf")),
            ],
        },
    ],
    ..CardRules::EMPTY
};

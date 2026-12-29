pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrificeAnyNumberForPower(SacrificeFilter::OTHER_CREATURE),
                Instruction::ExileTopCastFree {
                    amount: AmountValue::SacrificedPower,
                    kinds: INSTANT_OR_SORCERY,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

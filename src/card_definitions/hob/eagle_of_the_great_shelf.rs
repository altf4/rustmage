// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                other: true,
                ..CountFilter::controlled(CREATURE_KIND)
            })),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

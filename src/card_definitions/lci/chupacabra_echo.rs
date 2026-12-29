const PERMANENT_CARDS: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(PERMANENT_CARDS),
            power: -1,
            toughness: -1,
        }],
    }],
    ..CardRules::EMPTY
};

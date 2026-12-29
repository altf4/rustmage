const GRAVEYARD_PERMANENTS: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(GRAVEYARD_PERMANENTS),
            power: -1,
            toughness: -1,
        }],
    }],
    ..CardRules::EMPTY
};

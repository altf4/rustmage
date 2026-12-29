const GRAVEYARD_CREATURES: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::MENACE,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(GRAVEYARD_CREATURES),
                power: 1,
                toughness: 0,
            },
        ],
    }],
    ..CardRules::EMPTY
};

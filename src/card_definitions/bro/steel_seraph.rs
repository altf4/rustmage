pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::ChooseGrantKeywords {
            subject: Subject::Targets,
            choices: &[Keywords::FLYING, Keywords::VIGILANCE, Keywords::LIFELINK],
        }],
    }],
    extras: &CardExtras {
        prototype: Some(Card(6952)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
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

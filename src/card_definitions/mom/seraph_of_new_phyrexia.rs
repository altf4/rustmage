pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 17,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 3),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::HandToTop,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: 2,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ShuffleDepartedSourceIntoOwnerLibrary,
                Instruction::Scry(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};

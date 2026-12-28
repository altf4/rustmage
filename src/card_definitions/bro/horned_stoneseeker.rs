pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    subtype: Some("Powerstone"),
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            }],
        },
    ],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};

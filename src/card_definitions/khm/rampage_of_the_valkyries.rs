pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5569), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentWithSubtypeDies("Angel"),
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};

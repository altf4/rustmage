pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapPermanents(2),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                amount: AmountValue::Fixed(2),
                optional_skip: Some(1),
            },
            Instruction::Discover(AmountValue::Fixed(3)),
        ],
    }],
    ..CardRules::EMPTY
};

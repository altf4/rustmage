pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ARTIFACT,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(2),
            },
            Instruction::draw(1),
            Instruction::grow(Subject::Source, 2, 0),
        ],
    }],
    ..CardRules::EMPTY
};

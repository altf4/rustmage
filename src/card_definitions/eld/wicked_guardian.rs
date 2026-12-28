pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DamageChosenPermanent(2),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::OTHER_CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};

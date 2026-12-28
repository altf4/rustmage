pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapAnyUntappedPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::RememberedCount,
                power: 1,
                toughness: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

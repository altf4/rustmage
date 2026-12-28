pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentLandEntersAfterAnother,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::EventPlayer,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};

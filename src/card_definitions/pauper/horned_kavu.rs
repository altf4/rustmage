pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::ReturnToHand,
                any: &[
                    CostMatch::Color(ChoiceColor::Red),
                    CostMatch::Color(ChoiceColor::Green),
                ],
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

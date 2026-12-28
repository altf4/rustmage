pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::ReturnToHand,
                any: &[
                    CostMatch::Color(ChoiceColor::Green),
                    CostMatch::Color(ChoiceColor::White),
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

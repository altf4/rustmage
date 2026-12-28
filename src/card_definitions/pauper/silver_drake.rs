pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::ReturnToHand,
                any: &[
                    CostMatch::Color(ChoiceColor::White),
                    CostMatch::Color(ChoiceColor::Blue),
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

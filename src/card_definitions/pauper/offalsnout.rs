const EVOKE: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::Black]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras {
        evoke_costs: &[EVOKE],
        cost_alternatives: &[EVOKE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

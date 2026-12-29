const EVOKE: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::White]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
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

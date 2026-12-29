const EVOKE: ManaCost = ManaCost::with_symbols(4, &[ChoiceColor::Red]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::LAND),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[EVOKE],
        cost_alternatives: &[EVOKE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

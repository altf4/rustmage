const EVOKE: ManaCost = ManaCost::with_symbols(4, &[ChoiceColor::Green]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::create_tokens(Card(13275), 1)],
        ),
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

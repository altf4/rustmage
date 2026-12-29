pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(2),
            )])],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::RemoveAllCounters],
        },
    ],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Purging Stormbrood // Absorb Essence"),
        omen_spell: Some(Card(5228)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

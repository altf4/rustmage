// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantCreatureAbility {
            filter: CreatureFilter::YOURS,
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::AddCombatRed(AmountValue::Fixed(5))],
    )],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessBasic,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::AddCombatRed(AmountValue::Fixed(4))],
    )],
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
        ),
    ],
    ..CardRules::EMPTY
};

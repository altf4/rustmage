// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage_amount(AmountValue::ManaSpent),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        flashback_cost: Some(ManaCost::with_symbols(
            6,
            &[ChoiceColor::White, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

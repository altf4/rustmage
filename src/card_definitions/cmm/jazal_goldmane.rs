// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2])),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_ATTACKERS,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::AllAttackingCreatures),
                keywords: Keywords::NONE,
            },
        )],
    )],
    ..CardRules::EMPTY
};

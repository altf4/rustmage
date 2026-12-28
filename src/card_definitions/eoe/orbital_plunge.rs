// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(6)),
            Instruction::IfNoExcessDamage { skip: 1 },
            Instruction::create_tokens(Card(5238), 1),
        ],
    ),
    ..CardRules::EMPTY
};

const PARTY: AmountValue = AmountValue::Stat(StatValue::PartySize);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::DamageScaled(AmountValue::Sum(&[PARTY, PARTY]))],
    ),
    ..CardRules::EMPTY
};

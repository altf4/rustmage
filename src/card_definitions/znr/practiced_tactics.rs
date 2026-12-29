const PARTY: AmountValue = AmountValue::Stat(StatValue::PartySize);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::damage_amount(AmountValue::Sum(&[
            PARTY, PARTY,
        ]))],
    ),
    ..CardRules::EMPTY
};

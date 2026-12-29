pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1 | 16,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::ReturnToBattlefieldWithCounterIfKinds {
            kind: CounterKind::PlusOne,
            kinds: 1,
        }],
    ),

    ..CardRules::EMPTY
};

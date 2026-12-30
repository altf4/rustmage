pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::ReturnToBattlefieldWithCounterIfKinds {
            kind: CounterKind::PlusOne,
            kinds: CREATURE_KIND,
        }],
    ),

    ..CardRules::EMPTY
};

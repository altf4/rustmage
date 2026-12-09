pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 17,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        }),
        &[Instruction::ReturnToBattlefieldWithCounterIfKinds {
            kind: CounterKind::PlusOne,
            kinds: 1,
        }],
    ),

    ..CardRules::EMPTY
};

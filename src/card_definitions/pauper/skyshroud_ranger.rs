pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::MayPutHandLand {
            tapped: false,
            skip: 0,
        }])
    }],
    ..CardRules::EMPTY
};

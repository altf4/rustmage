pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ARTIFACT,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                tapped: true,
                ..ObjectTarget::ANY
            }),
        ])),
        &[Instruction::DESTROY, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};

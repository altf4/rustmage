pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::SPELL,
            TargetRule::NONLAND_PERMANENT,
            TargetRule::graveyard(0, TargetRelation::Any),
        ])),
        &[Instruction::OwnerLibrary],
    ),
    ..CardRules::EMPTY
};

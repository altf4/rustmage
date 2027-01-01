pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Destroy all Dragon creatures",
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Subtype("Dragon")],
                effect: BattlefieldGroupEffect::Destroy,
            }],
        ),
        SpellMode::untargeted(
            "Destroy all non-Dragon creatures",
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Dragon")],
                effect: BattlefieldGroupEffect::Destroy,
            }],
        ),
    ]),
    ..CardRules::EMPTY
};

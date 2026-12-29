// The copied artifact exception is copiable. The temporary haste is granted separately.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Red],
            ))
        },
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::CreateTemporaryArtifactCopy],
    )],
    ..CardRules::EMPTY
};

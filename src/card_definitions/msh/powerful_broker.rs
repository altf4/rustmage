// Complete frozen Oracle and pinned Java; counter additions use ordinary replacement events.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PERMANENT,
            ])),
            &[Instruction::AddOneOfEachCounterKind],
        )
    }],
    ..CardRules::EMPTY
};

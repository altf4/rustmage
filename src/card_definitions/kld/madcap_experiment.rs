pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RevealUntilMatchToBattlefieldRememberCount(LibrarySelectionFilter::Kinds(
                ARTIFACT_KIND,
            )),
            Instruction::DamagePlayers(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

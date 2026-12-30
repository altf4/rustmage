// Oracle and official Star Trek release notes; pinned XMage class is absent.
const OWN_EQUIPMENT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(ARTIFACT_KIND),
    predicate: &TargetPredicate::Subtype("Equipment"),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateEquipmentForSource {
            token: Card(6015),
            amount: 1,
        },
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(OWN_EQUIPMENT),
        &[Instruction::CopyControlledEquipmentTokensFromTargetUntilEndOfTurn],
    )],
    ..CardRules::EMPTY
};

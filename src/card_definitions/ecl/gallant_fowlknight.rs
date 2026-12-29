// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
        Instruction::grant_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Kithkin")]),
            Keywords::FIRST_STRIKE,
        ),
    ])],
    ..CardRules::EMPTY
};

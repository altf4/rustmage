// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            max_mana: 6,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};

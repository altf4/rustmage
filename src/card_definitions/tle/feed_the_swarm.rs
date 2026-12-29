// Capture mana value before the destruction; indestructibility does not prevent life loss.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(1 | 32)),
        &[Instruction::DestroyLoseManaValue],
    ),
    ..CardRules::EMPTY
};

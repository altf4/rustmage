// Capture mana value before the destruction; indestructibility does not prevent life loss.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | ENCHANTMENT_KIND,
        )),
        &[Instruction::DestroyLoseManaValue],
    ),
    ..CardRules::EMPTY
};

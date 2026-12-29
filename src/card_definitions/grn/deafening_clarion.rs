const DAMAGE: Instruction =
    Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(3));
const LIFELINK: Instruction =
    Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::LIFELINK);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Deal 3 damage to each creature", &[DAMAGE]),
        SpellMode::untargeted("Creatures you control gain lifelink", &[LIFELINK]),
        SpellMode::untargeted("Choose both modes", &[DAMAGE, LIFELINK]),
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

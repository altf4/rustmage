const DAMAGE: Instruction =
    Instruction::damage_group(&[BattlefieldFilter::CREATURE], AmountValue::Fixed(3));
const LIFELINK: Instruction = Instruction::grant_creatures(CreatureSet::YOURS, Keywords::LIFELINK);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 3 damage to each creature",
            targets: TargetPlan::NONE,
            program: &[DAMAGE],
        },
        SpellMode {
            text: "Creatures you control gain lifelink",
            targets: TargetPlan::NONE,
            program: &[LIFELINK],
        },
        SpellMode {
            text: "Choose both modes",
            targets: TargetPlan::NONE,
            program: &[DAMAGE, LIFELINK],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

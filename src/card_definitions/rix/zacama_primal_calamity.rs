// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    keywords: Keywords::VIGILANCE
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastByController,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_LANDS,
            BattlefieldGroupEffect::UNTAP,
        )],
    )],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(3)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            program: &[Instruction::gain_life(3)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};

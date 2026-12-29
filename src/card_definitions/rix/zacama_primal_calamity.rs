// Direct typed behavior from the paired Oracle and pinned XMage sources.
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
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            one(TargetRule::CREATURE),
            &[Instruction::damage(3)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            &[Instruction::gain_life(3)],
        ),
    ],
    ..CardRules::EMPTY
};

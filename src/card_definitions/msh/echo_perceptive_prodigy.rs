// Direct typed ability-copy behavior from full frozen Oracle and pinned Java.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)),
        one(TargetRule::YourAbilityFromSourceKinds {
            kinds: CREATURE_KIND,
        }),
        &[Instruction::COPY_TARGET_ABILITY],
    )],
    ..CardRules::EMPTY
};

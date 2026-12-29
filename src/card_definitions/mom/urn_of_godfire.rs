pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
            one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::RED],
                discard: true,
                ..ActivationCost::mana(ManaCost::BLACK)
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};

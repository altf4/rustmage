pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LookAtOpponentFaceDownCreatures],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        &[Instruction::surveil(2), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

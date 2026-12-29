const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(8)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Equip(EquipMode::Standard)],
        sorcery: true,
        ..ACTIVATION
    }],

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(10, 10),
            StaticAbilityFragment::RemoveAttachedKeywords(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};

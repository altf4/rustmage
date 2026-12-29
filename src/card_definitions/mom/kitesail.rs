const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(2)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Equip(EquipMode::Standard)],
        sorcery: true,
        ..ACTIVATION
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};

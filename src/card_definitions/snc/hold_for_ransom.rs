const COMBAT: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(COMBAT)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            }],
        },
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(7)),
            &[
                Instruction::SacrificeAttachmentGrantor,
                Instruction::Draw(PlayerSet::EventObjectController, AmountValue::Fixed(1)),
            ],
        )
    }],
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
const ACTIVATION: ActivatedAbility =
    ActivatedAbility::untargeted(ActivationCost::mana(generic(1)), &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ACTIVATION.cost
            },
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::ReturnAttachmentGrantorToHand,
            ],
            ..ACTIVATION
        },
        ActivatedAbility {
            sorcery: true,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::Equip(EquipMode::Standard)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};

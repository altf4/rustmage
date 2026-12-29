const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        },
        StaticAbilityFragment::AttachmentActivation {
            ability: 2,
            tap_attachment: false,
        },
    ],
}];
const EQUIP: ActivatedAbility = ActivatedAbility::equip(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GRANTS,
    activated: &[
        EQUIP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
            sorcery: false,
            ..EQUIP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(8))
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Discover(AmountValue::Fixed(10))],
            sorcery: false,
            ..EQUIP
        },
    ],
    ..CardRules::EMPTY
};

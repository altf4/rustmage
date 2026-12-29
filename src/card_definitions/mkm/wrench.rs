// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

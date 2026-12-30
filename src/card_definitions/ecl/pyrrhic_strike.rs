// Direct typed behavior from the pinned Oracle and XMage sources.
const ARTIFACT_OR_ENCHANTMENT: TargetRule = TargetRule::ARTIFACT_OR_ENCHANTMENT;
const CREATURE_AT_LEAST_THREE: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: CREATURE_KIND,
    min_mana: 3,
    ..ObjectTarget::ANY
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target creature with mana value 3 or greater.",
            targets: one(CREATURE_AT_LEAST_THREE),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(ARTIFACT_OR_ENCHANTMENT),
                TargetSpec::one(CREATURE_AT_LEAST_THREE),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    extras: &CardExtras {
        blight: Some(BlightSpec {
            amount: 2,
            normal_modes: 3,
            paid_modes: 4,
        }),
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

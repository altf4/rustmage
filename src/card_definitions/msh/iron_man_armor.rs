// The conditional animation is checked during resolution, not activation.
const EQUIPPED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(2, 1),
        StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
    ],
}];
const CREATURE_YOU_CONTROL: TargetSpec = TargetSpec::one(TargetRule::YOUR_CREATURE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(CREATURE_YOU_CONTROL),
        program: &[Instruction::AttachSource],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::AnimateSourceWithAbilityIfNoncreature {
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Construct", "Hero"]),
                    base: Some((0, 0)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
                kind: crate::engine::SelfGrantedAbilityKind::ControllerArtifactBonus,
            }],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(2)),
                TargetPlan::Single(CREATURE_YOU_CONTROL),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        },
    ],
    static_groups: EQUIPPED,
    ..CardRules::EMPTY
};

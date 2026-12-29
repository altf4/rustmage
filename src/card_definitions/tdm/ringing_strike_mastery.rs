// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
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
    triggers: &[TriggeredAbility::enters(&[Instruction::Tap(
        Subject::Attached,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(5)),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};

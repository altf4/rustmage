pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(2)),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        }],
    }],
    ..CardRules::EMPTY
};

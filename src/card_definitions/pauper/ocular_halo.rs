pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility::tap(&[Instruction::draw(1)]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
            &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::VIGILANCE,
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],

    ..CardRules::EMPTY
};

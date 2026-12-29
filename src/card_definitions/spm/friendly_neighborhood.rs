pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5314),
        3,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                power: 1,
                toughness: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};

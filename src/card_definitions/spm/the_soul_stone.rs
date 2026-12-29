// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::HarnessedTrigger(0)],
    }],
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileControlled,
                    filter: SacrificeFilter::CREATURE,
                }),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Black]))
            },
            &[Instruction::HarnessSource],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::YOUR_UPKEEP),
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};

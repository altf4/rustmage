const DOMAIN: CardExtras = CardExtras {
    activation_generic_reductions: &[(
        0,
        ActivationGenericReduction::Stat {
            value: StatValue::ControllerDomain,
            multiplier: 1,
        },
    )],
    ..CardExtras::EMPTY
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Green])),
            &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnSource(ReturnSpec::OWNER.tapped()),
                Instruction::GrantEntryResultPermanentAbility(
                    rustmage_core::engine::SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
            ],
        )
    }],
    extras: &DOMAIN,
    ..CardRules::EMPTY
};

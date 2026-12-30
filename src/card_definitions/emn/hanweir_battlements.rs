const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(18034),
    partner: Card::from_catalogue_id(18107),
    combined: Card::from_catalogue_id(18163),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Red, ChoiceColor::Red],
            )),
            &[Instruction::MeldIfOwned(
                PAIR,
                MeldCondition::OwnedPair(rustmage_core::PermanentType::Creature),
            )],
        ),
    ],
    ..CardRules::EMPTY
};

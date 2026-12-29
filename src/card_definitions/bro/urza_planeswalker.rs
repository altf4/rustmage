pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
                &[
                    Instruction::ReduceSpellCostsOfKindsThisTurn {
                        kinds: ARTIFACT_KIND | INSTANT_OR_SORCERY,
                        amount: 2,
                    },
                    Instruction::gain_life(2),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::draw(2), Instruction::discard(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::create_tokens(Card::from_catalogue_id(6973), 2)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::NONLAND_PERMANENT),
                &[Instruction::EXILE],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-10),
                &[
                    Instruction::grant_group(
                        BattlefieldGroup::ControlledBy {
                            players: PlayerSet::Controller,
                            kinds: ARTIFACT_KIND | PLANESWALKER_KIND,
                        },
                        Keywords::INDESTRUCTIBLE,
                    ),
                    Instruction::affect_group(
                        BattlefieldGroup::NONLAND_PERMANENTS,
                        BattlefieldGroupEffect::Destroy,
                    ),
                ],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyTwice],
    }],
    extras: &CardExtras {
        starting_loyalty: 7,
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

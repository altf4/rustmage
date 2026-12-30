use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PLANESWALKERS,
                predicates: &[TargetPredicate::Colors(colors::RED)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::Loyalty,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            }],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::CreateTokensWithPermanentKeywordsThenCleanup {
                token: Card::from_catalogue_id(10915),
                amount: AmountValue::Fixed(2),
                keywords: Keywords::HASTE,
                cleanup: TokenCleanup::NextEndStepSacrifice,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Object(ObjectTarget {
                kinds: INSTANT_OR_SORCERY,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: true,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

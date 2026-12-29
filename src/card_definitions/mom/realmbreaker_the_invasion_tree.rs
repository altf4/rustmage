use rustmage_core::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::OPPONENT),
            &[
                Instruction::mill(PlayerSet::Targeted, 3),
                Instruction::CaptureEntryResult,
                Instruction::ChooseTargetPlayerGraveyardLandReturn { tapped: true },
                Instruction::GrantEntryResultPermanentAbility(
                    SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(10)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Praetor"),
                u64::MAX,
                false,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};

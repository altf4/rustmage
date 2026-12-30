// Direct typed rules from pinned Oracle and XMage sources; gated pending integration.
const OWN_CREATURES: CountFilter = CountFilter::controlled(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LoyaltyAbilityActivated,
        &[Instruction::create_tokens(Card(5298), 1)],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::Count(OWN_CREATURES)),
                ),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::DamageCreaturesExceptControlledTokens(4)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

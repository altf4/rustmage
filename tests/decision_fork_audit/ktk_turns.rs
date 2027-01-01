use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const REPLACE: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileSelfForExtraTurn),
            ..CardExtras::EMPTY
        },
        ..opener(2, 2)
    };
    const OTHER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileAllCardsAndTokens),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    for extra in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears", "Rest in Peace", "Shock"])
            .rules("Grizzly Bears", &REPLACE)
            .rules("Rest in Peace", &OTHER)
            .start(audit);
        let card = t.id("Grizzly Bears");
        t.cast("Shock", Some(Target::Card(card)));
        t.pass();
        assert_eq!(t.kind(), K::ZoneReplacement);
        let effect = if extra {
            ZoneReplacementKind::ExileForExtraTurn
        } else {
            ZoneReplacementKind::Exile
        };
        t.act(Action::ChooseZoneReplacement { effect });
        assert_eq!(t.game().object_view(card).zone, Zone::Exile);
        t.main_phase(2);
        assert_eq!(t.game().state.active, if extra { P0 } else { P1 });
    }

    // The same player can apply either a one-shot or an ongoing skip.
    // Force the flip through a played static ability to avoid seed assumptions.
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::FirstCoinFlipsHeads,
                StaticAbilityFragment::SkipExtraTurns,
            ],
        }],
        ..opener(1, 1)
    };
    const SKIP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[
                Instruction::FlipCoinsSkipTurns { coins: 1 },
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    for accept in [false, true] {
        let mut t = Deal::new(&["Savannah Lions", "Opt"])
            .rules("Savannah Lions", &PROVIDER)
            .rules("Opt", &SKIP)
            .start(audit);
        t.cast("Opt", Some(Target::Player(P0)));
        t.pass();
        t.until(K::SpendTurnSkip);
        t.act(Action::ChooseOptional { accept });
        t.main_phase(2);
        assert_eq!(t.game().state.active, P1);
        assert_eq!(
            t.game().observe(P0).players[0].turns_to_skip,
            u64::from(!accept)
        );
    }
}

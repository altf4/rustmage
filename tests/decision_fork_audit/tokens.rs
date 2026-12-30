use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    mandatory_attachment_after_control_change(audit);
    // Use the existing Lost Mine graph to exercise taking and retaking the
    // initiative, including a fork at the subsequent room choice (CR 727).
    {
        const TAKE: CardRules = spell(&[Instruction::TakeInitiative(&[Card::from_catalogue_id(
            8694,
        )])]);
        let mut t = Deal::new(&["Opt", "Shock"])
            .rules("Opt", &TAKE)
            .rules("Shock", &TAKE)
            .start(audit);
        t.resolve("Opt");
        t.pass(); // inherent venture
        t.pass(); // Cave Entrance
        t.first(K::EffectLibrary);
        t.resolve("Shock");
        t.pass();
        t.first(K::DungeonRoom);
        t.pass();
    }
    {
        let mut t = Deal::new(&["Cori-Steel Cutter", "Kin-Tree Nurturer"]).start(audit);
        t.resolve("Cori-Steel Cutter");
        t.resolve("Kin-Tree Nurturer");
        t.pick(|a| matches!(a, Action::ChooseCreatedToken { .. }));
        t.pass();
        t.pass();
        t.first(K::Endure);
    }
    {
        const COPY: CardRules =
            on_creature(&[Instruction::CreateHastyCopyWithSagaLore { maximum: 3 }]);
        let mut t = Deal::new(&["Opt", "Summon: Anima"])
            .rules("Opt", &COPY)
            .start(audit);
        t.resolve("Summon: Anima");
        t.pass();
        t.cast("Opt", Some(t.target("Summon: Anima")));
        t.pass();
        t.first(K::CopiedSagaLore);
    }
    {
        const BODY: CardRules = opener(4, 4);
        let mut t = Deal::new(&["Short Bow", "Unexpected Request"])
            .other(&["Hill Giant"])
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.resolve("Short Bow");
        t.cast("Unexpected Request", Some(t.target("Hill Giant")));
        t.pass();
        t.pick(|a| matches!(a, Action::ChooseEquipmentAttachment { equipment: Some(_) }));
    }
    {
        let mut t = Deal::new(&[
            "Doubling Season",
            "Doubling Season",
            "Bear Cub",
            "Royal Treatment",
        ])
        .start(audit);
        t.resolve("Doubling Season");
        t.resolve("Doubling Season");
        t.resolve("Bear Cub");
        t.cast("Royal Treatment", Some(t.target("Bear Cub")));
        t.pass();
        t.first(K::Replacement);
        t.first(K::Role);
    }
    {
        let mut t = Deal::new(&["Secret Door"]).start(audit);
        t.resolve("Secret Door");
        for visit in 0..2 {
            t.announce_ability("Secret Door", 0);
            t.finish_payment();
            t.pass();
            if visit == 0 {
                t.act(Action::ChooseDungeon {
                    dungeon: named("Lost Mine of Phandelver"),
                });
                t.pass();
                t.first(K::EffectLibrary);
            } else {
                t.first(K::DungeonRoom);
            }
        }
    }
}

fn mandatory_attachment_after_control_change(audit: &mut Audit) {
    const BLADE: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::JobSelect { token: Card(5328) }],
        }],
        ..CardRules::EMPTY
    };
    const STEAL: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::opposing_permanent(16))),
            ..ability(&[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }])
        }],
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Doubling Season", "Short Bow"])
        .other(&["Swiftfoot Boots"])
        .rules("Short Bow", &BLADE)
        .rules("Swiftfoot Boots", &STEAL)
        .start(audit);
    t.resolve("Doubling Season");
    t.resolve("Short Bow");
    let blade = t.id("Short Bow");
    let p0_trigger = t.game().state.stack.last().unwrap();
    assert_eq!(p0_trigger.controller, P0);
    t.act(Action::Pass);
    t.announce_ability("Swiftfoot Boots", 0);
    t.target_card("Short Bow");
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(blade).controller, P1);
    t.pass();
    assert_eq!(t.kind(), K::CreatedToken);
    assert_eq!(t.game().actor(), Some(P1));
    t.pick(|a| matches!(a, Action::ChooseCreatedToken { .. }));
    let recipient = t.game().object_view(blade).attached_to.unwrap();
    assert_eq!(t.game().object_view(recipient.card).controller, P0);
}

use super::*;

const BODY: CardRules = opener(3, 4);

pub(super) fn exercise(audit: &mut Audit) {
    loyalty_copy_retargets(audit);
    // These declarations all change either what can be targeted or the
    // remaining cost clauses. Carry each choice through actual payment.
    for (name, answer) in [
        ("Cinder Strike", Action::ChooseBlight { pay: true }),
        ("Cruel Alliance", Action::ChooseTeamwork { pay: true }),
        ("Light 'Em Up", Action::ChooseCasualty { pay: true }),
        ("Molten Exhale", Action::ChooseCastBehold { pay: true }),
        (
            "Into the Flood Maw",
            Action::ChooseGift {
                beneficiary: Some(P1),
            },
        ),
    ] {
        let mut t = Deal::new(&[name, "Grizzly Bears", "Bear Cub", "Shivan Dragon"])
            .other(&["Hill Giant"])
            .rules("Grizzly Bears", &BODY)
            .rules("Bear Cub", &BODY)
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.announce(name);
        t.act(answer);
        t.target_card("Hill Giant");
        t.finish_payment();
        if name == "Light 'Em Up" {
            t.until(K::Retarget);
            t.first(K::Retarget);
        }
    }
    for (name, answer) in [
        ("Manifold Mouse", Action::ChooseOffspring { pay: true }),
        ("Vineshaper Prodigy", Action::ChooseKicker { pay: true }),
        ("Archangel of Wrath", Action::ChooseKickerCosts { slots: 3 }),
    ] {
        let mut t = Deal::new(&[name]).start(audit);
        t.announce(name);
        t.act(answer);
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Farsight Ritual"]).start(audit);
        t.announce("Farsight Ritual");
        t.pick(|a| matches!(a, Action::ChooseBargain { sacrifice: Some(_) }));
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Celestial Reunion", "Grizzly Bears", "Bear Cub"]).start(audit);
        t.announce("Celestial Reunion");
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseBeholdType {
                    creature_type: Some(_)
                }
            )
        });
        t.act(Action::ChooseX { value: 2 });
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Defiler of Dreams", "Fog Bank"]).start(audit);
        t.resolve("Defiler of Dreams");
        t.announce("Fog Bank");
        t.act(Action::ChooseDefiler { pay: true });
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Raiding Schemes", "Fog Bank", "Fog Bank", "Divination"])
            .rules("Fog Bank", &BODY)
            .start(audit);
        t.resolve("Raiding Schemes");
        t.announce("Divination");
        t.act(Action::ChooseConspire { pay: true });
        t.finish_payment();
    }
}

fn loyalty_copy_retargets(audit: &mut Audit) {
    const NEXT_COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CopyNextInstantSorceryOrLoyalty { ability: 0 }],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::DelayedInstantSorceryOrLoyalty,
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCapturedSpellOrActivatedAbility { amount: 2 }],
        }],
        ..CardRules::EMPTY
    };
    let walker = "Chandra, Dressed to Kill";
    let mut t = Deal::new(&["Opt", walker])
        .rules("Opt", &NEXT_COPY)
        .start(audit);
    t.resolve(walker);
    t.resolve("Opt");
    t.announce_ability(walker, 0);
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.finish_payment();
    t.until(K::Retarget);
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.kind(), K::Retarget);
    t.act(Action::FinishStackTargets);
    for _ in 0..3 {
        t.pass();
    }
    assert_eq!(t.game().state.players[P0.index()].life, 19);
    assert_eq!(t.game().state.players[P1.index()].life, 18);
}

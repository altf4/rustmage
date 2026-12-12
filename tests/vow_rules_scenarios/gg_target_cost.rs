use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SACRIFICE: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(1),
                        CostMatch::TokenWithSubtype("Blood"),
                    ],
                },
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
#[test]
fn an_alternative_sacrifice_excludes_the_source_only_for_its_creature_clause() {
    let p = Player::P0;
    let blood = Card::from_catalogue_id(5346);
    let _r = fixture_rules::activate(&[(Card::HillGiant, &SACRIFICE)]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let activation = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let physical = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    g.apply_temporary_copy(
        g.object_ref(physical),
        CopyRecipe::new(blood),
        CopyDeadline::EndOfTurn,
    );
    assert!(g.has_subtype(physical, "Blood") && !g.object_view(physical).is_token());
    let foreign = spawn(&mut g, p.other(), blood, Zone::Battlefield);
    reject(&mut g, activation.clone());
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let token = spawn(&mut g, p, blood, Zone::Battlefield);
    let life = g.state.players[p.index()].life;
    act(&mut g, activation);
    for id in [source, physical, foreign] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    for id in [bear, token] {
        let mut branch = g.clone();
        let action = Action::ChooseAdditionalCost {
            object: g.object_ref(id),
        };
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        branch.apply_index(p, branch.revision(), index).unwrap();
        let mut raw = g.clone();
        act(&mut raw, action);
        assert_eq!(raw.snapshot(), branch.snapshot());
        pay(&mut raw);
        settle(&mut raw);
        assert!(!raw.on_battlefield(id));
        assert_eq!(raw.state.players[p.index()].life, life + 2);
    }
    // A token copy of a Blood with this activated ability can pay its own Blood clause.
    drop(_r);
    let _r = fixture_rules::activate(&[(blood, &SACRIFICE)]);
    let mut both = scenario(p);
    let token = spawn(&mut both, p, blood, Zone::Battlefield);
    act(
        &mut both,
        Action::AnnounceActivate {
            card: token,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = both.object_ref(token);
    act(&mut both, Action::ChooseAdditionalCost { object });
    pay(&mut both);
    settle(&mut both);
    assert!(!both.on_battlefield(token));
}

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTargetedByAuraSpell {
            enchanted_creature: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTargetedByAuraSpell {
            enchanted_creature: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COPIER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpell {
            prior_spells: false,
        }],
    }],
    ..CardRules::EMPTY
};
fn advance(g: &mut Game) {
    choose(g, |a| {
        matches!(
            a,
            Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
        )
    });
}
#[test]
fn auras_trigger_for_their_enchanted_creature_independent_of_controller_and_copy_retargeting() {
    let p = Player::P0;
    let card = Card::from_name("Maze's Mantle").unwrap();
    let _r = fixture_rules::activate(&[
        (Card::HillGiant, &FRONT),
        (card, &BACK),
        (Card::from_name("Ghost Vacuum").unwrap(), &COPIER),
    ]);
    let mut g = scenario(p);
    let first = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spirit = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, spirit, None);
    settle(&mut g);
    let baseline = g.state.players[p.index()].life;
    let aura = spawn(&mut g, p, card, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(first)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, baseline + 1);
    let blast = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, blast, Some(Target::Card(spirit)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, baseline + 1);
    g.record_control(g.object_ref(spirit), p.other(), None);
    let enemy_life = g.state.players[p.other().index()].life;
    put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
    let cast_aura = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, cast_aura, Some(Target::Card(first)));
    for _ in 0..32 {
        if g.legal_actions().contains(&Action::FinishStackTargets) {
            break;
        }
        advance(&mut g);
    }
    let saved = g.snapshot();
    let provisional_life = g.state.players[p.index()].life;
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(spirit),
        },
    );
    assert_eq!(g.state.players[p.index()].life, provisional_life); // target edits are provisional
    act(&mut g, Action::FinishStackTargets);
    for _ in 0..48 {
        if g.state.pending == Pending::Priority
            && g.state.resolving.is_none()
            && g.state.stack.is_empty()
        {
            break;
        }
        advance(&mut g);
    }
    assert_eq!(g.state.players[p.index()].life, baseline + 2);
    assert_eq!(g.state.players[p.other().index()].life, enemy_life + 1);
    g.restore(&saved).unwrap();
    act(&mut g, Action::FinishStackTargets);
    for _ in 0..48 {
        if g.state.pending == Pending::Priority
            && g.state.resolving.is_none()
            && g.state.stack.is_empty()
        {
            break;
        }
        advance(&mut g);
    }
    assert_eq!(g.state.players[p.index()].life, baseline + 3);
}

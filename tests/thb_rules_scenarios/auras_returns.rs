//! Exact graveyard returns, non-targeted attachment choices and new Aura forms.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const PROTECT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    exhaust: false,
    cost: ActivationCost {
        colored: [1, 0, 0, 0, 1, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::INDESTRUCTIBLE,
    }],
};
const RETURN_AS_AURA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceAsCreatureAura { activation: 1 }],
    }],
    activated: &[
        PROTECT,
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..PROTECT
        },
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(32)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_EVERYTHING,
    ..CardRules::EMPTY
};
const HIDDEN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
fn murder(g: &mut Game, p: Player, id: CardId) {
    let kill = put(g, p, "Murder", Zone::Hand);
    cast(g, kill, Some(Target::Card(id)));
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
}

#[test]
fn a_stolen_creature_returns_blank_with_a_new_activation_on_the_aura_itself() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RETURN_AS_AURA),
        (Card::GoblinPiker, &PROTECTED),
        (Card::HillGiant, &HIDDEN),
        (Card::Divination, &COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let protected = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let id = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    g.change_controller(g.object_ref(id), p);
    let printed = Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(g.legal_actions().contains(&printed));
    murder(&mut g, p, id);
    let mut stale = g.clone();
    stale.move_object(id, Zone::Hand);
    stale.move_object(id, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let attach = |g: &Game, card| Action::ChooseAuraAttachment {
        object: g.object_ref(card),
    };
    for target in [protected, other] {
        let action = attach(&g, target);
        reject(&mut g, action);
    }
    let action = attach(&g, host);
    branch(&mut g, action);
    settle(&mut g);
    let aura = g.object_view(id);
    assert_eq!(
        (aura.owner, aura.controller, aura.kinds, aura.attached_to),
        (p.other(), p, 32, Some(g.object_ref(host)))
    );
    assert!(aura.has_subtype("Aura") && !aura.has_subtype("Bear"));
    assert!(!aura.keywords.contains(Keywords::TRAMPLE));
    reject(&mut g, printed.clone());
    reject(
        &mut g,
        Action::AnnounceReturnedAuraAbility {
            grantor: aura.reference,
        },
    );
    let acquired=g.legal_actions().into_iter().find(|action|matches!(action,Action::AnnounceSelfGrantedAbility{source,..} if *source==aura.reference)).unwrap();
    let mut copy = g.clone();
    let spell = spawn(&mut copy, p, Card::Divination, Zone::Hand);
    cast(&mut copy, spell, Some(Target::Card(id)));
    settle(&mut copy);
    let token = copy
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap();
    assert!(token.kinds & 1 != 0 && token.has_subtype("Bear") && !token.has_subtype("Aura"));
    assert!(token.keywords.contains(Keywords::TRAMPLE));
    let mut blink = g.clone();
    blink.move_object(id, Zone::Exile);
    blink.move_object(id, Zone::Battlefield);
    assert!(blink.object_view(id).has_subtype("Bear"));
    assert!(blink.keywords(id).contains(Keywords::TRAMPLE));
    reject(&mut blink, acquired.clone());
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, acquired.clone());
    g.state.players[p.index()].mana[4] = 1;
    branch(&mut g, acquired);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        aura.reference
    );
    g.move_object(id, Zone::Hand);
    settle(&mut g);
    assert!(g.keywords(host).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(other).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn no_legal_creature_means_no_return_and_losing_the_enchant_ability_ends_the_aura() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RETURN_AS_AURA),
        (Card::GoblinPiker, &PROTECTED),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let mut legal = g.clone();
    murder(&mut g, p, id);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let bearer = put(&mut legal, p, "Bear Cub", Zone::Battlefield);
    murder(&mut legal, p, id);
    act(&mut legal, Action::Pass);
    act(&mut legal, Action::Pass);
    let object = legal.object_ref(bearer);
    branch(&mut legal, Action::ChooseAuraAttachment { object });
    settle(&mut legal);
    let source = legal.object_ref(id);
    legal.remove_abilities_exact(&[source], source, p, AnimationDuration::Permanent);
    legal.give_priority();
    settle(&mut legal);
    assert_eq!(legal.object_view(id).zone, Zone::Graveyard);
    assert!(legal.object_view(id).has_subtype("Bear"));
}
